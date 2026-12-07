//! Systems of linear equations, in real numbers and exactly in whole ones.
//!
//! An equation is written as the coefficients of its unknowns and the value they must add up to:
//! `2x + 3y = 7` is `([2, 3], 7)`. The equations are solved by Gauss–Jordan elimination. The unknowns
//! are taken one after another: an equation that still has the unknown is divided by its coefficient,
//! which expresses the unknown through the later ones, and the unknown is removed from every other
//! equation. An unknown that no remaining equation has is free. So when the equations leave a choice,
//! it is the later unknowns that stay free.

use std::fmt;

use num_integer::Integer;
use num_rational::Ratio;
use num_traits::{CheckedDiv, CheckedMul, CheckedSub, Zero};

/// An exact number: a fraction of two whole numbers.
pub type Fraction = Ratio<i128>;

/// What a system of equations says about its unknowns.
#[derive(Debug, Clone, PartialEq)]
pub enum Solution<T> {
    /// No values of the unknowns satisfy every equation.
    None,
    /// The only values of the unknowns that do, in the order of the unknowns.
    Unique(Vec<T>),
    /// There are infinitely many: some unknowns can have any values, and the others follow from them.
    Family(Family<T>),
}

impl<T: Scalar> Solution<T> {
    /// The value the unknown has in every solution, or `None` if there is no such value: nothing
    /// satisfies the equations, the solutions differ in the unknown, or there is no such unknown.
    pub fn determined(&self, unknown: usize) -> Option<T> {
        match self {
            Self::None => None,
            Self::Unique(values) => values.get(unknown).copied(),
            Self::Family(family) => family.determined(unknown),
        }
    }
}

/// Solves equations in real numbers.
///
/// Rounding makes exact zeros rare, so a number counts as zero when it is a billion times smaller
/// than the largest number its column had.
pub fn solve<R: AsRef<[f64]>>(equations: &[(R, f64)]) -> Result<Solution<f64>, LinearError> {
    let (rows, unknowns) = augmented(equations, |number| number)?;
    if rows.iter().flatten().any(|number| !number.is_finite()) {
        return Err(LinearError::NotFinite);
    }
    eliminate(rows, unknowns)
}

/// Solves equations with whole coefficients and values exactly: nothing is rounded, the unknowns are
/// found as fractions. See [`whole_numbers`] and [`Family::whole_at`] for the solutions in whole numbers.
pub fn solve_exact<R, I>(equations: &[(R, I)]) -> Result<Solution<Fraction>, LinearError>
where
    R: AsRef<[I]>,
    I: Copy + Into<i128>,
{
    let (rows, unknowns) = augmented(equations, |number: I| Fraction::from_integer(number.into()))?;
    match eliminate(rows, unknowns)? {
        Solution::Family(mut family) => {
            family.whole = family
                .dependent
                .iter()
                .map(WholeDependent::of)
                .collect::<Option<_>>()
                .ok_or(LinearError::Overflow)?;
            Ok(Solution::Family(family))
        }
        other => Ok(other),
    }
}

/// The values as whole numbers, or `None` if one of them is not whole.
pub fn whole_numbers(values: &[Fraction]) -> Result<Option<Vec<i64>>, LinearError> {
    if !values.iter().all(Fraction::is_integer) {
        return Ok(None);
    }
    let fit = |value: &Fraction| i64::try_from(value.to_integer()).ok();
    let whole = values.iter().map(fit).collect::<Option<_>>();
    whole.map(Some).ok_or(LinearError::Overflow)
}

/// The solutions of a system that has infinitely many of them.
#[derive(Debug, Clone, PartialEq)]
pub struct Family<T> {
    unknowns: usize,
    free: Vec<usize>,
    dependent: Vec<Dependent<T>>,
    /// The dependent unknowns once more, in whole numbers: only an exact family has them.
    whole: Vec<WholeDependent>,
}

/// An unknown that follows from the free ones: it is the constant minus every free unknown
/// multiplied by its coefficient.
#[derive(Debug, Clone, PartialEq)]
struct Dependent<T> {
    unknown: usize,
    constant: T,
    coefficients: Vec<T>,
}

/// A dependent unknown with its fractions brought to one denominator.
#[derive(Debug, Clone, PartialEq)]
struct WholeDependent {
    unknown: usize,
    constant: i128,
    coefficients: Vec<i128>,
    denominator: i128,
}

impl<T: Scalar> Family<T> {
    /// The unknowns that can have any values, in increasing order.
    pub fn free(&self) -> &[usize] {
        &self.free
    }

    /// The solution in which the free unknowns have the given values, one for each of [`Family::free`].
    pub fn at(&self, free: &[T]) -> Result<Vec<T>, LinearError> {
        self.check_count(free.len())?;
        let mut solution = vec![T::ZERO; self.unknowns];
        for (unknown, value) in self.free.iter().zip(free) {
            solution[*unknown] = *value;
        }
        for dependent in &self.dependent {
            let mut terms = dependent.coefficients.iter().zip(free);
            let value = terms.try_fold(dependent.constant, |sum, (coefficient, value)| {
                sum.minus_product(*coefficient, *value)
            });
            solution[dependent.unknown] = value.ok_or(LinearError::Overflow)?;
        }
        Ok(solution)
    }

    /// The value the unknown has in every solution of the family, or `None` if the solutions differ
    /// in it: the unknown is free or follows from a free one. See also [`Solution::determined`].
    pub fn determined(&self, unknown: usize) -> Option<T> {
        let follows = |dependent: &&Dependent<T>| dependent.unknown == unknown;
        let dependent = self.dependent.iter().find(follows)?;
        let ignored = |coefficient: &T| coefficient.weight(T::ZERO) == 0.0;
        dependent
            .coefficients
            .iter()
            .all(ignored)
            .then_some(dependent.constant)
    }

    fn check_count(&self, found: usize) -> Result<(), LinearError> {
        let expected = self.free.len();
        if found == expected {
            Ok(())
        } else {
            Err(LinearError::WrongFreeCount { expected, found })
        }
    }
}

impl Family<Fraction> {
    /// The solution in which the free unknowns have the given whole values, one for each of
    /// [`Family::free`], or `None` if some unknown is not whole in it.
    ///
    /// It is counted in whole numbers only, so trying many values is fast.
    pub fn whole_at(&self, free: &[i64]) -> Result<Option<Vec<i64>>, LinearError> {
        self.check_count(free.len())?;
        let mut solution = vec![0; self.unknowns];
        for (unknown, value) in self.free.iter().zip(free) {
            solution[*unknown] = *value;
        }
        for dependent in &self.whole {
            let mut terms = dependent.coefficients.iter().zip(free);
            let numerator = terms.try_fold(dependent.constant, |sum, (coefficient, value)| {
                i128::checked_sub(sum, i128::checked_mul(*coefficient, i128::from(*value))?)
            });
            let numerator = numerator.ok_or(LinearError::Overflow)?;
            if numerator % dependent.denominator != 0 {
                return Ok(None);
            }
            let value = i64::try_from(numerator / dependent.denominator);
            solution[dependent.unknown] = value.map_err(|_| LinearError::Overflow)?;
        }
        Ok(Some(solution))
    }
}

impl WholeDependent {
    /// `None` if the common denominator does not fit its 128 bits.
    fn of(dependent: &Dependent<Fraction>) -> Option<Self> {
        let fractions = || std::iter::once(&dependent.constant).chain(&dependent.coefficients);
        let denominator = fractions().try_fold(1i128, |common, fraction| {
            let denominator = *fraction.denom();
            (common / common.gcd(&denominator)).checked_mul(denominator)
        })?;
        let scaled =
            |fraction: &Fraction| (denominator / *fraction.denom()).checked_mul(*fraction.numer());
        Some(Self {
            unknown: dependent.unknown,
            constant: scaled(&dependent.constant)?,
            coefficients: dependent
                .coefficients
                .iter()
                .map(scaled)
                .collect::<Option<_>>()?,
            denominator,
        })
    }
}

/// The equations as rows of numbers, the value of an equation after its coefficients, and the
/// number of the unknowns.
fn augmented<T, R, I>(
    equations: &[(R, I)],
    number: impl Fn(I) -> T,
) -> Result<(Vec<Vec<T>>, usize), LinearError>
where
    R: AsRef<[I]>,
    I: Copy,
{
    let unknowns = equations.first().map_or(0, |(row, _)| row.as_ref().len());
    let row = |(index, (coefficients, value)): (usize, &(R, I))| {
        let coefficients = coefficients.as_ref();
        if coefficients.len() != unknowns {
            return Err(LinearError::UnevenEquation { equation: index });
        }
        let numbers = coefficients.iter().chain(std::iter::once(value));
        Ok(numbers.map(|item| number(*item)).collect())
    };
    let rows = equations
        .iter()
        .enumerate()
        .map(row)
        .collect::<Result<_, _>>()?;
    Ok((rows, unknowns))
}

/// Gauss–Jordan elimination, see the description of the module.
fn eliminate<T: Scalar>(
    mut rows: Vec<Vec<T>>,
    unknowns: usize,
) -> Result<Solution<T>, LinearError> {
    let tolerances: Vec<T> = (0..=unknowns)
        .map(|column| T::tolerance(rows.iter().map(|row| row[column])))
        .collect();

    // the unknown that every finished row expresses; the finished rows are the first ones
    let mut expressed = Vec::new();
    for unknown in 0..unknowns {
        let finished = expressed.len();
        let Some(chosen) = heaviest(&rows[finished..], unknown, tolerances[unknown]) else {
            continue;
        };
        rows.swap(finished, finished + chosen);

        let divisor = rows[finished][unknown];
        for number in rows[finished].iter_mut() {
            *number = number.quotient(divisor).ok_or(LinearError::Overflow)?;
        }
        let expressing = rows[finished].clone();
        for (index, row) in rows.iter_mut().enumerate() {
            let factor = row[unknown];
            if index == finished || factor.weight(T::ZERO) == 0.0 {
                continue;
            }
            for (number, expressing) in row.iter_mut().zip(&expressing) {
                let reduced = number.minus_product(factor, *expressing);
                *number = reduced.ok_or(LinearError::Overflow)?;
            }
            row[unknown] = T::ZERO;
        }
        expressed.push(unknown);
    }

    // an equation left without unknowns says `0 = value`
    let contradicts = |row: &Vec<T>| row[unknowns].weight(tolerances[unknowns]) > 0.0;
    if rows[expressed.len()..].iter().any(contradicts) {
        return Ok(Solution::None);
    }
    if expressed.len() == unknowns {
        let values = rows.iter().take(unknowns).map(|row| row[unknowns]);
        return Ok(Solution::Unique(values.collect()));
    }

    let free: Vec<usize> = (0..unknowns)
        .filter(|unknown| !expressed.contains(unknown))
        .collect();
    // what rounding left of a free unknown in a row is not a dependence on it
    let coefficient = |row: &Vec<T>, free: usize| {
        if row[free].weight(tolerances[free]) > 0.0 {
            row[free]
        } else {
            T::ZERO
        }
    };
    let dependent = expressed.iter().zip(&rows).map(|(unknown, row)| Dependent {
        unknown: *unknown,
        constant: row[unknowns],
        coefficients: free.iter().map(|free| coefficient(row, *free)).collect(),
    });
    Ok(Solution::Family(Family {
        unknowns,
        dependent: dependent.collect(),
        free,
        whole: Vec::new(),
    }))
}

/// The row in which the unknown weighs the most, if any row has it at all.
fn heaviest<T: Scalar>(rows: &[Vec<T>], unknown: usize, tolerance: T) -> Option<usize> {
    let mut heaviest = None;
    let mut largest = 0.0;
    for (index, row) in rows.iter().enumerate() {
        let weight = row[unknown].weight(tolerance);
        if weight > largest {
            largest = weight;
            heaviest = Some(index);
        }
    }
    heaviest
}

/// A number the equations can be solved in: `f64` or [`Fraction`].
pub trait Scalar: Copy + fmt::Debug + sealed::Sealed {
    #[doc(hidden)]
    const ZERO: Self;

    /// How small a number of the column must be to count as zero.
    #[doc(hidden)]
    fn tolerance(column: impl Iterator<Item = Self>) -> Self;

    /// Zero for a number that counts as zero; otherwise the larger, the better the number is to divide by.
    #[doc(hidden)]
    fn weight(self, tolerance: Self) -> f64;

    /// `None` if the result cannot be represented.
    #[doc(hidden)]
    fn quotient(self, divisor: Self) -> Option<Self>;

    /// `self - a * b`, or `None` if the result cannot be represented.
    #[doc(hidden)]
    fn minus_product(self, a: Self, b: Self) -> Option<Self>;
}

impl Scalar for f64 {
    const ZERO: Self = 0.0;

    fn tolerance(column: impl Iterator<Item = Self>) -> Self {
        const SHARE: f64 = 1e-9;
        column.map(f64::abs).fold(0.0, f64::max) * SHARE
    }

    /// Dividing by the largest number keeps the rounding errors the smallest.
    fn weight(self, tolerance: Self) -> f64 {
        if self.abs() > tolerance {
            self.abs()
        } else {
            0.0
        }
    }

    fn quotient(self, divisor: Self) -> Option<Self> {
        Some(self / divisor)
    }

    fn minus_product(self, a: Self, b: Self) -> Option<Self> {
        Some(self - a * b)
    }
}

impl Scalar for Fraction {
    const ZERO: Self = Fraction::new_raw(0, 1);

    fn tolerance(_: impl Iterator<Item = Self>) -> Self {
        Self::ZERO
    }

    /// Fractions are exact: any of them that is not zero is as good to divide by as another.
    fn weight(self, _: Self) -> f64 {
        if self.is_zero() { 0.0 } else { 1.0 }
    }

    fn quotient(self, divisor: Self) -> Option<Self> {
        self.checked_div(&divisor)
    }

    fn minus_product(self, a: Self, b: Self) -> Option<Self> {
        self.checked_sub(&a.checked_mul(&b)?)
    }
}

mod sealed {
    pub trait Sealed {}
    impl Sealed for f64 {}
    impl Sealed for super::Fraction {}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinearError {
    /// An equation, counted from zero, has another number of coefficients than the first one.
    UnevenEquation { equation: usize },
    /// A coefficient or a value is infinite or is not a number.
    NotFinite,
    /// The numbers of an exact calculation do not fit their 128 bits.
    Overflow,
    /// A family was asked for a solution with another number of values than it has free unknowns.
    WrongFreeCount { expected: usize, found: usize },
}

impl fmt::Display for LinearError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnevenEquation { equation } => write!(
                f,
                "equation {} has another number of coefficients than the first one",
                equation + 1
            ),
            Self::NotFinite => {
                f.write_str("a number of an equation is infinite or is not a number")
            }
            Self::Overflow => {
                f.write_str("the numbers of the equations are too large to solve them exactly")
            }
            Self::WrongFreeCount { expected, found } => write!(
                f,
                "{expected} values of the free unknowns are expected, there are {found}"
            ),
        }
    }
}

impl std::error::Error for LinearError {}

#[cfg(test)]
mod tests {
    use super::*;

    fn fraction(numerator: i128, denominator: i128) -> Fraction {
        Fraction::new(numerator, denominator)
    }

    #[test]
    fn the_only_solution_is_exact() {
        // 2x + 3y = 7, x - y = 1
        let solution = solve_exact(&[([2, 3], 7), ([1, -1], 1)]).unwrap();
        let Solution::Unique(values) = solution else {
            panic!("{solution:?}");
        };
        assert_eq!(whole_numbers(&values), Ok(Some(vec![2, 1])));

        // 2x + 4y = 3, x - y = 0: both are a half
        let halves = solve_exact(&[([2, 4], 3), ([1, -1], 0)]).unwrap();
        assert_eq!(halves, Solution::Unique(vec![fraction(1, 2); 2]));
        assert_eq!(whole_numbers(&[fraction(1, 2); 2]), Ok(None));
    }

    #[test]
    fn equations_may_repeat_or_contradict_each_other() {
        let repeated = [([1, 1], 3), ([2, 2], 6), ([1, -1], 1)];
        let solution = solve_exact(&repeated).unwrap();
        assert_eq!(
            solution,
            Solution::Unique(vec![fraction(2, 1), fraction(1, 1)])
        );

        let contradicting = [([1, 1], 3), ([2, 2], 7)];
        assert_eq!(solve_exact(&contradicting), Ok(Solution::None));
    }

    #[test]
    fn later_unknowns_stay_free() {
        // x + y + z = 6, x - y = 0: z is free, x = y = 3 - z/2
        let solution = solve_exact(&[([1, 1, 1], 6), ([1, -1, 0], 0)]).unwrap();
        let Solution::Family(family) = solution else {
            panic!("{solution:?}");
        };
        assert_eq!(family.free(), [2]);
        assert_eq!(family.whole_at(&[2]), Ok(Some(vec![2, 2, 2])));
        assert_eq!(family.whole_at(&[-4]), Ok(Some(vec![5, 5, -4])));
        assert_eq!(family.whole_at(&[1]), Ok(None));
        let halves = vec![fraction(5, 2), fraction(5, 2), fraction(1, 1)];
        assert_eq!(family.at(&[fraction(1, 1)]), Ok(halves));
        assert_eq!(
            family.whole_at(&[1, 2]),
            Err(LinearError::WrongFreeCount {
                expected: 1,
                found: 2
            })
        );
    }

    #[test]
    fn an_unknown_in_the_middle_can_be_free() {
        // x + 2y = 4, z = 5: y is free
        let solution = solve_exact(&[([1, 2, 0], 4), ([0, 0, 1], 5)]).unwrap();
        let Solution::Family(family) = solution else {
            panic!("{solution:?}");
        };
        assert_eq!(family.free(), [1]);
        assert_eq!(family.whole_at(&[3]), Ok(Some(vec![-2, 3, 5])));
    }

    #[test]
    fn an_unknown_can_be_determined_while_others_stay_free() {
        // x + y + z = 6, x + y - z = 2: z = 2, y is free, x = 4 - y
        let solution = solve_exact(&[([1, 1, 1], 6), ([1, 1, -1], 2)]).unwrap();
        assert!(matches!(solution, Solution::Family(_)));
        assert_eq!(solution.determined(2), Some(fraction(2, 1)));
        assert_eq!(solution.determined(0), None);
        assert_eq!(solution.determined(1), None);
        assert_eq!(solution.determined(3), None);
    }

    #[test]
    fn the_only_solution_determines_every_unknown() {
        // 2x + 3y = 7, x - y = 1
        let solution = solve_exact(&[([2, 3], 7), ([1, -1], 1)]).unwrap();
        assert_eq!(solution.determined(0), Some(fraction(2, 1)));
        assert_eq!(solution.determined(1), Some(fraction(1, 1)));
        assert_eq!(solution.determined(2), None);
    }

    #[test]
    fn contradicting_equations_determine_nothing() {
        let solution = solve_exact(&[([1, 1], 3), ([2, 2], 7)]).unwrap();
        assert_eq!(solution.determined(0), None);
    }

    #[test]
    fn real_numbers_are_solved_within_rounding() {
        // 0.1x + 0.2y = 0.5, 3x - y = 1
        let solution = solve(&[([0.1, 0.2], 0.5), ([3.0, -1.0], 1.0)]).unwrap();
        let Solution::Unique(values) = solution else {
            panic!("{solution:?}");
        };
        assert!((values[0] - 1.0).abs() < 1e-12 && (values[1] - 2.0).abs() < 1e-12);
    }

    #[test]
    fn rounding_does_not_hide_parallel_lines() {
        // the second equation is the first one multiplied by 0.1, which no float does exactly
        let same_line = [([0.3, 0.7], 1.1), ([0.03, 0.07], 0.11)];
        assert!(matches!(solve(&same_line), Ok(Solution::Family(_))));
        let parallel = [([0.3, 0.7], 1.1), ([0.03, 0.07], 0.12)];
        assert_eq!(solve(&parallel), Ok(Solution::None));
    }

    #[test]
    fn rounding_does_not_hide_a_determined_unknown() {
        // 0.1x + 0.7y + z = 2.8, 0.3x + 2.1y + 0.5z = 3.4: z = 2, y is free, x = 8 - 7y;
        // the second equation has the x and y of the first one multiplied by 3, which no float does exactly
        let solution = solve(&[([0.1, 0.7, 1.0], 2.8), ([0.3, 2.1, 0.5], 3.4)]).unwrap();
        assert!(matches!(solution, Solution::Family(_)));
        let z = solution.determined(2).unwrap();
        assert!((z - 2.0).abs() < 1e-12);
        assert_eq!(solution.determined(0), None);
        assert_eq!(solution.determined(1), None);
    }

    #[test]
    fn wrong_equations_are_errors() {
        let uneven = [(vec![1, 2], 3), (vec![1], 1)];
        assert_eq!(
            solve_exact(&uneven),
            Err(LinearError::UnevenEquation { equation: 1 })
        );
        assert_eq!(solve(&[([f64::NAN], 1.0)]), Err(LinearError::NotFinite));
    }

    #[test]
    fn numbers_too_large_are_an_error_not_a_wrong_answer() {
        let large = i64::MAX;
        let equations = [
            ([large, large - 2, large - 4], 1),
            ([large - 6, large - 10, large - 12], 2),
            ([large - 16, large - 18, large - 22], 3),
        ];
        assert_eq!(solve_exact(&equations), Err(LinearError::Overflow));
    }

    #[test]
    fn no_equations_leave_nothing_to_find() {
        let none: [([i64; 0], i64); 0] = [];
        assert_eq!(solve_exact(&none), Ok(Solution::Unique(Vec::new())));
        assert_eq!(solve_exact(&[([0i64; 0], 1)]), Ok(Solution::None));
    }
}
