//! Hints for a text input: password display and keyboard attributes.
use serde::{Deserialize, Serialize};

/// How a password field draws its value. Either password mode keeps copy and
/// cut off.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PasswordMode {
    /// Not a password field.
    #[default]
    Off,
    /// One dot for each grapheme.
    Hidden,
    /// The value, on request of the user.
    Shown,
}

/// The soft keyboard that a web host asks for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum InputMode {
    #[default]
    Text,
    None,
    Decimal,
    Numeric,
    Telephone,
    Search,
    Email,
    Url,
}

impl InputMode {
    /// The value of the HTML `inputmode` attribute.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::None => "none",
            Self::Decimal => "decimal",
            Self::Numeric => "numeric",
            Self::Telephone => "tel",
            Self::Search => "search",
            Self::Email => "email",
            Self::Url => "url",
        }
    }
}

/// The action label of the Enter key on a soft keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EnterKeyHint {
    Enter,
    Done,
    Go,
    Next,
    Previous,
    Search,
    Send,
}

impl EnterKeyHint {
    /// The value of the HTML `enterkeyhint` attribute.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Enter => "enter",
            Self::Done => "done",
            Self::Go => "go",
            Self::Next => "next",
            Self::Previous => "previous",
            Self::Search => "search",
            Self::Send => "send",
        }
    }
}

/// What a text input is for. The default is a plain field.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TextInputHints {
    pub password: PasswordMode,
    pub input_mode: InputMode,
    pub enter_key_hint: Option<EnterKeyHint>,
    /// The HTML `autocomplete` value. `None` means `off`.
    pub autocomplete: Option<String>,
    pub spellcheck: bool,
}

impl TextInputHints {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn password(mut self, password: PasswordMode) -> Self {
        self.password = password;
        self
    }
    pub fn input_mode(mut self, mode: InputMode) -> Self {
        self.input_mode = mode;
        self
    }
    pub fn enter_key_hint(mut self, hint: EnterKeyHint) -> Self {
        self.enter_key_hint = Some(hint);
        self
    }
    pub fn autocomplete(mut self, value: impl Into<String>) -> Self {
        self.autocomplete = Some(value.into());
        self
    }
    pub fn spellcheck(mut self, spellcheck: bool) -> Self {
        self.spellcheck = spellcheck;
        self
    }
}
