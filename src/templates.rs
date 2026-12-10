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

pub struct Dashboard {
    pub greeting: String,
    pub greeting_source: String,
    pub quotes: Vec<Quote>,
    pub status: StatusCorner,
}

/// Templates are compiled into the binary; only the stylesheet and icons
/// are served from disk.
pub struct Templates {
    env: Environment<'static>,
}

impl Templates {
    pub fn new() -> Self {
        let mut env = Environment::new();
        env.add_template("login.html", include_str!("../templates/login.html"))
            .expect("login template is valid");
        env.add_template("dashboard.html", include_str!("../templates/dashboard.html"))
            .expect("dashboard template is valid");
        Self { env }
    }

    pub fn render_login(&self, error: Option<&str>, name: &str) -> String {
        self.env
            .get_template("login.html")
            .expect("login template exists")
            .render(context! { error => error, name => name })
            .expect("login template renders")
    }

    pub fn render_dashboard(&self, dashboard: Dashboard) -> String {
        self.env
            .get_template("dashboard.html")
            .expect("dashboard template exists")
            .render(context! {
                greeting => dashboard.greeting,
                greeting_source => dashboard.greeting_source,
                quotes => dashboard.quotes,
                status => context! {
                    uptime => dashboard.status.uptime,
                    load_1m => dashboard.status.load_1m,
                    load_5m => dashboard.status.load_5m,
                    load_15m => dashboard.status.load_15m,
                    memory => dashboard.status.memory,
                    disk => dashboard.status.disk,
                    server_age => dashboard.status.server_age,
                },
            })
            .expect("dashboard template renders")
    }
}
