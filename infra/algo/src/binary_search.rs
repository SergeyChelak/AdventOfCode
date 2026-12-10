//! Binary search through whole numbers.

use std::ops::{Bound, RangeBounds};

use num_traits::PrimInt;

/// The first number of the range for which the condition holds, if there is one. The condition must
/// not hold up to some number and hold for every number from it on: the range is halved with every
/// question.
///
/// A range may have no upper end, as `1..` has: the end is looked for with a step that doubles.
/// The first error of the condition ends the search.
pub fn binary_search<T: PrimInt, E>(
    range: impl RangeBounds<T>,
    mut condition: impl FnMut(T) -> Result<bool, E>,
) -> Result<Option<T>, E> {
    let one = T::one();
    let mut low = match range.start_bound() {
        Bound::Included(start) => *start,
        Bound::Excluded(start) => match start.checked_add(&one) {
            Some(next) => next,
            None => return Ok(None),
        },
        Bound::Unbounded => T::min_value(),
    };
    let mut found = None;
    let mut high = match range.end_bound() {
        Bound::Included(end) => *end,
        Bound::Excluded(end) => match end.checked_sub(&one) {
            Some(last) => last,
            None => return Ok(None),
        },
        Bound::Unbounded => {
            let mut step = one;
            loop {
                let far = low.checked_add(&(step - one)).unwrap_or(T::max_value());
                if condition(far)? {
                    if far == low {
                        return Ok(Some(far));
                    }
                    found = Some(far);
                    break far - one;
                }
                if far == T::max_value() {
                    return Ok(None);
                }
                low = far + one;
                step = step.checked_add(&step).unwrap_or(T::max_value());
            }
        }
    };
    while low <= high {
        let middle = middle(low, high);
        if condition(middle)? {
            found = Some(middle);
            if middle == low {
                break;
            }
            high = middle - one;
        } else {
            if middle == high {
                break;
            }
            low = middle + one;
        }
    }
    Ok(found)
}

/// A number between the two that is found without leaving the type, however far apart they are.
fn middle<T: PrimInt>(low: T, high: T) -> T {
    let two = T::one() + T::one();
    if low < T::zero() && high >= T::zero() {
        (low + high) / two
    } else {
        low + (high - low) / two
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::convert::Infallible;

    fn from(threshold: i32) -> impl FnMut(i32) -> Result<bool, Infallible> {
        move |number| Ok(number >= threshold)
    }

    #[test]
    fn first_number_with_the_condition_is_found() {
        assert_eq!(binary_search(0..100, from(37)), Ok(Some(37)));
        assert_eq!(binary_search(0..=100, from(100)), Ok(Some(100)));
        assert_eq!(binary_search(-50..50, from(-7)), Ok(Some(-7)));
        assert_eq!(binary_search(5..9, from(0)), Ok(Some(5)));
    }

    #[test]
    fn nothing_is_found_where_the_condition_never_holds() {
        assert_eq!(binary_search(0..100, from(100)), Ok(None));
        assert_eq!(binary_search(0..=99, from(100)), Ok(None));
    }

    #[test]
    fn empty_range_has_nothing_to_find() {
        assert_eq!(binary_search(7..7, from(0)), Ok(None));
        assert_eq!(
            binary_search(0u8..0, |_| Ok::<_, Infallible>(true)),
            Ok(None)
        );
    }

    #[test]
    fn every_small_range_agrees_with_a_plain_scan() {
        for start in -6..=6 {
            for end in -6..=7 {
                for threshold in -8..=9 {
                    let holds = |number: &i32| *number >= threshold;
                    assert_eq!(
                        binary_search(start..end, from(threshold)),
                        Ok((start..end).find(holds))
                    );
                    assert_eq!(
                        binary_search(start..=end, from(threshold)),
                        Ok((start..=end).find(holds))
                    );
                }
            }
        }
    }

    #[test]
    fn range_is_halved_with_every_question() {
        let mut asked = 0;
        let found = binary_search(0..1_000_000, |number| {
            asked += 1;
            Ok::<_, Infallible>(number >= 123_456)
        });
        assert_eq!(found, Ok(Some(123_456)));
        assert!(asked <= 20, "{asked} questions");
    }

    #[test]
    fn range_without_an_upper_end_is_searched_with_a_doubling_step() {
        for threshold in 1u64..2000 {
            let mut asked = 0;
            let found = binary_search(1u64.., |number| {
                asked += 1;
                Ok::<_, Infallible>(number >= threshold)
            });
            assert_eq!(found, Ok(Some(threshold)));
            assert!(asked <= 22, "{asked} questions for {threshold}");
        }
    }

    #[test]
    fn search_works_at_the_ends_of_a_type() {
        let never = |_| Ok::<_, Infallible>(false);
        assert_eq!(binary_search(250u8.., never), Ok(None));
        assert_eq!(
            binary_search(0u8.., |number| Ok::<_, Infallible>(number == 255)),
            Ok(Some(255))
        );
        assert_eq!(
            binary_search(i8::MIN..=i8::MAX, |number| Ok::<_, Infallible>(
                number >= 100
            )),
            Ok(Some(100))
        );
        assert_eq!(
            binary_search(.., |number: i8| Ok::<_, Infallible>(number >= -100)),
            Ok(Some(-100))
        );
    }

    #[test]
    fn first_error_of_the_condition_ends_the_search() {
        let mut asked = 0;
        let found = binary_search(0..100, |_| {
            asked += 1;
            Err::<bool, _>("broken")
        });
        assert_eq!(found, Err("broken"));
        assert_eq!(asked, 1);
    }
}
