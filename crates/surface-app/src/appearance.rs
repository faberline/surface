/// A light or dark appearance reported by the platform window. The host
/// reports it; an application chooses how to apply it to its own paint
/// roles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Appearance {
    Light,
    Dark,
}
