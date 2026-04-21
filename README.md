# Safe Math

This crate provides a convenience macro `safe_math!({})` that allows to replace all
possible math operations inside a given block with their safe alternatives.

Instead of returning `Option<T>` it returns `Result<T, SafeMathError>` which captures
operation kind, code and location. This allow to know exactly where error happened.

For example:

```rust
// this function
fn foo() -> Result<u64, SafeMathError> {
    Ok(safe_math!({
        let n = a * b;
        let d = a + b
        n / d
    }))
}

// will be replaced with
fn foo() -> Result<u64, SafeMathError> {
    Ok({
        let n = a
            .checked_mul(&b)?
            .ok_or(::safe_math::SafeMathError {
                op: ::safe_math::CheckedOp::CheckedMul,
                repr: stringify!(a * b),
                file: file!(),
                line: line!(),
                column: column!(),
            })?;
        let d = a
            .checked_add(&b)?
            .ok_or(::safe_math::SafeMathError {
                op: ::safe_math::CheckedOp::CheckedAdd,
                repr: stringify!(a + b),
                file: file!(),
                line: line!(),
                column: column!(),
            })?;
        n
            .checked_div(&d)?
            .ok_or(::safe_math::SafeMathError {
                op: ::safe_math::CheckedOp::CheckedDiv,
                repr: stringify!(n / d),
                file: file!(),
                line: line!(),
                column: column!(),
            })?
    })
}
```

Macro works with any values that implement checked operations from `num_traits` crate.
