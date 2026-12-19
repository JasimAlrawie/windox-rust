pub struct KromeState {
    pub url: String,
    pub status: String,
    pub body: String,
}

impl KromeState {
    pub fn new() -> Self {
        Self {
            url: "https://example.com".to_owned(),
            status: "Click Fetch to load preview or Open to launch browser".to_owned(),
            body: String::new(),
        }
    }

    pub fn fetch(&mut self) {
        let target = if self.url.starts_with("http://") || self.url.starts_with("https://") {
            self.url.clone()
        } else {
            format!("https://{}", self.url)
        };
        self.url = target.clone();
        match ureq::get(&target)
            .call()
            .and_then(|r| r.into_string().map_err(ureq::Error::from))
        {
            Ok(text) => {
                self.status = format!("Loaded {} bytes", text.len());
                self.body = if text.len() > 2500 {
                    format!("{}...", &text[..2500])
                } else {
                    text
                };
            }
            Err(e) => {
                self.status = format!("Error: {e}");
                self.body.clear();
            }
        }
    }
}
