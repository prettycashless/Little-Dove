use minijinja::{context, Environment};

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
        env.add_template("dove.html", include_str!("../templates/dove.html"))
            .expect("dove template is valid");
        Self { env }
    }

    pub fn render_login(&self, error: Option<&str>, name: &str) -> String {
        self.env
            .get_template("login.html")
            .expect("login template exists")
            .render(context! { error => error, name => name })
            .expect("login template renders")
    }

    pub fn render_dove(&self) -> String {
        self.env
            .get_template("dove.html")
            .expect("dove template exists")
            .render(())
            .expect("dove template renders")
    }
}
