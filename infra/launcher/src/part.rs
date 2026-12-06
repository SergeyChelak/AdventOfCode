//! What the launcher accepts as a part of a day.

use std::fmt::{self, Display};

use crate::{Context, Result};

/// A part of a day: a function from the parsed input to the answer.
///
/// A day never implements it by hand; any function of one of two shapes is a part:
///
/// ```ignore
/// fn part1(input: &Input) -> Result<Answer>
/// fn part1(input: &Input, ctx: &mut Context) -> Result<Answer>
/// ```
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be a part of a day",
    note = "a part is `fn(&Input) -> Result<Answer>` or `fn(&Input, &mut Context) -> Result<Answer>` with a printable `Answer`"
)]
pub trait Part<View: ?Sized, Shape> {
    /// Solves the part and gives its answer as text.
    fn answer(self, input: &View, ctx: &mut Context<'_>) -> Result<String>;
}

/// The shape of a part that takes the input only.
#[doc(hidden)]
pub struct Plain;

/// The shape of a part that takes the input and the context.
#[doc(hidden)]
pub struct WithContext;

impl<View: ?Sized, Answer: Display, F> Part<View, Plain> for F
where
    F: FnOnce(&View) -> Result<Answer>,
{
    fn answer(self, input: &View, _: &mut Context<'_>) -> Result<String> {
        Ok(self(input)?.to_string())
    }
}

impl<View: ?Sized, Answer: Display, F> Part<View, WithContext> for F
where
    F: FnOnce(&View, &mut Context<'_>) -> Result<Answer>,
{
    fn answer(self, input: &View, ctx: &mut Context<'_>) -> Result<String> {
        Ok(self(input, ctx)?.to_string())
    }
}

/// The answer of a part that leaves nothing to compare: what it found was shown through
/// the context as a picture, or the puzzle has no such part.
pub struct NoAnswer;

impl Display for NoAnswer {
    fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
        Ok(())
    }
}
