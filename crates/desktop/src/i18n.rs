//! The two languages of the interface.

#[derive(Clone, Copy)]
pub struct Lang {
    spanish: bool,
}

impl Lang {
    pub fn new(code: &str) -> Self {
        Self { spanish: code == "es" }
    }

    pub fn t<'a>(self, english: &'a str, spanish: &'a str) -> &'a str {
        if self.spanish { spanish } else { english }
    }

    /// The tag that pages and servers see.
    pub fn tag(self) -> &'static str {
        if self.spanish { "es-ES" } else { "en-US" }
    }
}
