use minijinja::{context, Environment};

use crate::routes::quotes::Quote;

pub struct StatusCorner {
    pub uptime: String,
    pub load_1m: String,
    pub load_5m: String,
    pub load_15m: String,
    pub memory: Option<String>,
    pub disk: Option<String>,
    pub server_age: String,
}

pub struct Home {
    pub greeting: String,
    pub greeting_source: String,
}

/// Templates are compiled into the binary; only the stylesheet and icons
/// are served from disk.
pub struct Templates {
    env: Environment<'static>,
}

impl Templates {
    pub fn new() -> Self {
        let mut env = Environment::new();
        for (name, source) in [
            ("login.html", include_str!("../templates/login.html")),
            ("home.html", include_str!("../templates/home.html")),
            ("quotes.html", include_str!("../templates/quotes.html")),
            ("status.html", include_str!("../templates/status.html")),
        ] {
            env.add_template(name, source)
                .unwrap_or_else(|err| panic!("template {name} is invalid: {err}"));
        }
        Self { env }
    }

    pub fn render_login(&self, error: Option<&str>, name: &str) -> String {
        self.env
            .get_template("login.html")
            .expect("login template exists")
            .render(context! { error => error, name => name })
            .expect("login template renders")
    }

    pub fn render_home(&self, home: Home) -> String {
        self.env
            .get_template("home.html")
            .expect("home template exists")
            .render(context! {
                greeting => home.greeting,
                greeting_source => home.greeting_source,
            })
            .expect("home template renders")
    }

    pub fn render_quotes(&self, quotes: Vec<Quote>) -> String {
        self.env
            .get_template("quotes.html")
            .expect("quotes template exists")
            .render(context! { quotes => quotes })
            .expect("quotes template renders")
    }

    pub fn render_status(&self, status: StatusCorner) -> String {
        self.env
            .get_template("status.html")
            .expect("status template exists")
            .render(context! {
                uptime => status.uptime,
                load_1m => status.load_1m,
                load_5m => status.load_5m,
                load_15m => status.load_15m,
                memory => status.memory,
                disk => status.disk,
                server_age => status.server_age,
            })
            .expect("status template renders")
    }
}
