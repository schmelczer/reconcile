use crate::{DiffError, NumberOrText};

/// Apply a compact diff to its original text, limiting the result to `max_output_bytes`
/// UTF-8 bytes. Positive counts retain Unicode scalar values, negative counts delete
/// them, and strings insert new text. Any unconsumed suffix is omitted.
///
/// The output size is checked before allocating the result. Pass `usize::MAX`
/// to apply a diff without a caller-specified limit.
///
/// # Errors
///
/// Returns [`DiffError::OutputTooLarge`] if the result exceeds the byte limit,
/// [`DiffError::LengthExceedsOriginal`] if a range extends beyond the original,
/// or [`DiffError::LengthOverflow`] if a character count cannot fit in `usize`.
///
/// ```
/// use reconcile_text::{apply_diff, DiffError};
///
/// let diff = [1.into(), (-1).into(), "é".into()];
/// assert_eq!(apply_diff("🌍ab", &diff, 6)?, "🌍é");
/// assert_eq!(apply_diff("🌍ab", &diff, 5), Err(DiffError::OutputTooLarge { limit: 5 }));
/// # Ok::<(), DiffError>(())
/// ```
pub fn apply_diff(
    original: &str,
    diff: &[NumberOrText],
    max_output_bytes: usize,
) -> Result<String, DiffError> {
    let spans = diff_spans(original, diff);
    let size = spans.clone().try_fold(0_usize, |size, span| {
        size.checked_add(span?.len())
            .filter(|&size| size <= max_output_bytes)
            .ok_or(DiffError::OutputTooLarge {
                limit: max_output_bytes,
            })
    })?;

    let mut output = String::with_capacity(size);
    for span in spans {
        output.push_str(span?);
    }
    Ok(output)
}

fn diff_spans<'a>(
    original: &'a str,
    diff: &'a [NumberOrText],
) -> impl Iterator<Item = Result<&'a str, DiffError>> + Clone {
    let mut remaining = original.chars();
    let mut position = 0;
    diff.iter().map(move |operation| match operation {
        NumberOrText::Text(text) => Ok(text.as_str()),
        NumberOrText::Number(0) => Ok(""),
        NumberOrText::Number(length) => {
            let magnitude = length.unsigned_abs();
            let count = usize::try_from(magnitude)
                .map_err(|_| DiffError::LengthOverflow { value: magnitude })?;
            let before = remaining.as_str();
            if count > before.len() || remaining.nth(count - 1).is_none() {
                return Err(DiffError::LengthExceedsOriginal {
                    position,
                    requested: count,
                    available: before.chars().count(),
                });
            }
            position += count;
            if *length > 0 {
                Ok(&before[..before.len() - remaining.as_str().len()])
            } else {
                Ok("")
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_emitted_bytes_across_operations() {
        let diff = [0.into(), 1.into(), (-1).into(), "é".into(), 1.into()];
        assert_eq!(apply_diff("🌍界abc", &diff, 7).unwrap(), "🌍éa");
        assert_eq!(
            apply_diff("🌍界abc", &diff, 6),
            Err(DiffError::OutputTooLarge { limit: 6 })
        );
        assert_eq!(apply_diff("🌍界abc", &[(-2).into()], 0).unwrap(), "");
        assert_eq!(apply_diff("🌍界abc", &[], 0).unwrap(), "");
    }

    #[test]
    fn reports_remaining_characters_for_invalid_ranges() {
        for length in [2_i64, -2, i64::MIN, i64::MAX] {
            let magnitude = length.unsigned_abs();
            let expected = match usize::try_from(magnitude) {
                Ok(requested) => DiffError::LengthExceedsOriginal {
                    position: 1,
                    requested,
                    available: 1,
                },
                Err(_) => DiffError::LengthOverflow { value: magnitude },
            };
            assert_eq!(
                apply_diff("a🌍", &[1.into(), length.into()], usize::MAX),
                Err(expected)
            );
        }
    }
}
