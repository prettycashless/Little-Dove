use std::{cell::RefCell, rc::Rc};

use ld_core::{resolve, Destination, Tabs};
use slint::ComponentHandle;

mod page_view;

use page_view::PageView;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "ld_ui=info".into()),
        )
        .init();

    let ui = BrowserWindow::new()?;
    let tabs = Rc::new(RefCell::new(Tabs::new()));
    let view = page_view::open();

    tabs.borrow_mut().open("", false);

    ui.on_navigate({
        let ui = ui.as_weak();
        let tabs = tabs.clone();
        let view = view.clone();
        move |input| {
            let Some(ui) = ui.upgrade() else { return };
            let Some(destination) = resolve(&input) else { return };

            match destination {
                Destination::Url { url, display } => {
                    tabs.borrow_mut().navigate_active(url.clone());
                    ui.set_address(display.into());
                    view.load(&url);
                }
                Destination::Search { url, .. } => {
                    tabs.borrow_mut().navigate_active(url.clone());
                    ui.set_address(input.clone());
                    view.load(&url);
                }
            }

            sync(&ui, &tabs.borrow());
        }
    });

    ui.on_select_tab({
        let ui = ui.as_weak();
        let tabs = tabs.clone();
        let view = view.clone();
        move |index| {
            let Some(ui) = ui.upgrade() else { return };
            let id = tabs
                .borrow()
                .iter()
                .nth(index.max(0) as usize)
                .map(|tab| tab.id);
            if let Some(id) = id {
                if tabs.borrow_mut().activate(id) {
                    if let Some(url) = tabs.borrow().active_tab().and_then(|tab| tab.url()) {
                        view.load(url);
                    }
                    sync(&ui, &tabs.borrow());
                }
            }
        }
    });

    ui.on_new_tab({
        let ui = ui.as_weak();
        let tabs = tabs.clone();
        let view = view.clone();
        move || {
            let Some(ui) = ui.upgrade() else { return };
            tabs.borrow_mut().open("", false);
            view.clear();
            sync(&ui, &tabs.borrow());
        }
    });

    ui.on_new_incognito_tab({
        let ui = ui.as_weak();
        let tabs = tabs.clone();
        let view = view.clone();
        move || {
            let Some(ui) = ui.upgrade() else { return };
            tabs.borrow_mut().open("", true);
            view.clear();
            sync(&ui, &tabs.borrow());
        }
    });

    ui.on_close_incognito({
        let ui = ui.as_weak();
        let tabs = tabs.clone();
        let view = view.clone();
        move || {
            let Some(ui) = ui.upgrade() else { return };
            tabs.borrow_mut().close_incognito();
            view.clear();
            sync(&ui, &tabs.borrow());
        }
    });

    ui.on_reload({
        let tabs = tabs.clone();
        let view = view.clone();
        move || {
            if let Some(url) = tabs.borrow().active_tab().and_then(|tab| tab.url()) {
                view.load(url);
            }
        }
    });

    sync(&ui, &tabs.borrow());

    ui.run()
}

/// Pushes the tab model into the UI.
fn sync(ui: &BrowserWindow, tabs: &Tabs) {
    let infos: Vec<TabInfo> = tabs
        .iter()
        .map(|tab| TabInfo {
            title: if tab.title.is_empty() {
                title_for(tab.url())
            } else {
                tab.title.clone()
            }
            .into(),
            incognito: tab.incognito,
        })
        .collect();

    let active = tabs
        .active_tab()
        .and_then(|active| tabs.iter().position(|tab| tab.id == active.id))
        .unwrap_or(0);

    ui.set_tabs(slint::ModelRc::new(VecModel::from(infos)));
    ui.set_active(active as i32);

    let active_tab = tabs.active_tab();
    ui.set_incognito(active_tab.map(|tab| tab.incognito).unwrap_or(false));

    let address = active_tab
        .and_then(|tab| tab.url())
        .map(display_address)
        .unwrap_or_default();
    ui.set_address(address.into());

    let placeholder = if active_tab.and_then(|tab| tab.url()).map(str::is_empty).unwrap_or(true) {
        "The dove has not arrived"
    } else {
        ""
    };
    ui.set_placeholder(placeholder.into());
}

fn title_for(url: Option<&str>) -> String {
    match url {
        Some(url) if !url.is_empty() => display_address(url),
        _ => "New tab".to_string(),
    }
}

fn display_address(url: &str) -> String {
    url.strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .unwrap_or(url)
        .trim_end_matches('/')
        .to_string()
}
