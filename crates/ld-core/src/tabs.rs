//! Tabs: a small ordered set, one active at a time, each remembering its
//! own back/forward history. Incognito tabs are marked and can be swept
//! away together.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TabId(u64);

#[derive(Debug, Clone)]
pub struct Tab {
    pub id: TabId,
    pub incognito: bool,
    pub title: String,
    history: Vec<String>,
    index: usize,
}

impl Tab {
    /// The page currently shown, if any.
    pub fn url(&self) -> Option<&str> {
        self.history.get(self.index).map(String::as_str)
    }

    pub fn can_go_back(&self) -> bool {
        self.index > 0
    }

    pub fn can_go_forward(&self) -> bool {
        self.index + 1 < self.history.len()
    }

    /// Records a new page, dropping any forward history.
    fn visit(&mut self, url: String) {
        if self.url() == Some(url.as_str()) {
            return;
        }
        self.history.truncate(self.index + 1);
        self.history.push(url);
        self.index = self.history.len() - 1;
    }

    fn back(&mut self) -> Option<&str> {
        if self.can_go_back() {
            self.index -= 1;
        }
        self.url()
    }

    fn forward(&mut self) -> Option<&str> {
        if self.can_go_forward() {
            self.index += 1;
        }
        self.url()
    }
}

#[derive(Debug, Default)]
pub struct Tabs {
    tabs: Vec<Tab>,
    active: Option<TabId>,
    next_id: u64,
}

impl Tabs {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open(&mut self, url: impl Into<String>, incognito: bool) -> TabId {
        self.next_id += 1;
        let id = TabId(self.next_id);
        let mut tab = Tab {
            id,
            incognito,
            title: String::new(),
            history: Vec::new(),
            index: 0,
        };
        tab.visit(url.into());
        self.tabs.push(tab);
        self.active = Some(id);
        id
    }

    pub fn close(&mut self, id: TabId) -> Option<&Tab> {
        let position = self.tabs.iter().position(|tab| tab.id == id)?;
        self.tabs.remove(position);
        if self.active == Some(id) {
            self.active = self
                .tabs
                .get(position.min(self.tabs.len().saturating_sub(1)))
                .map(|tab| tab.id);
        }
        self.active_tab()
    }

    pub fn activate(&mut self, id: TabId) -> bool {
        if self.tabs.iter().any(|tab| tab.id == id) {
            self.active = Some(id);
            true
        } else {
            false
        }
    }

    pub fn active_tab(&self) -> Option<&Tab> {
        let id = self.active?;
        self.tabs.iter().find(|tab| tab.id == id)
    }

    pub fn active_tab_mut(&mut self) -> Option<&mut Tab> {
        let id = self.active?;
        self.tabs.iter_mut().find(|tab| tab.id == id)
    }

    /// Loads a page in the active tab, opening one if there is none.
    pub fn navigate_active(&mut self, url: impl Into<String>) {
        let url = url.into();
        match self.active_tab_mut() {
            Some(tab) => tab.visit(url),
            None => {
                self.open(url, false);
            }
        }
    }

    pub fn back(&mut self) -> Option<&str> {
        self.active_tab_mut()?.back()
    }

    pub fn forward(&mut self) -> Option<&str> {
        self.active_tab_mut()?.forward()
    }

    pub fn set_title(&mut self, id: TabId, title: impl Into<String>) {
        if let Some(tab) = self.tabs.iter_mut().find(|tab| tab.id == id) {
            tab.title = title.into();
        }
    }

    /// Closes every incognito tab - the "leave no trace" button.
    pub fn close_incognito(&mut self) {
        self.tabs.retain(|tab| !tab.incognito);

        let active_gone = self
            .active
            .map(|id| !self.tabs.iter().any(|tab| tab.id == id))
            .unwrap_or(false);
        if active_gone {
            self.active = self.tabs.last().map(|tab| tab.id);
        }
    }

    pub fn len(&self) -> usize {
        self.tabs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tabs.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Tab> {
        self.tabs.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_a_tab_makes_it_active() {
        let mut tabs = Tabs::new();
        let first = tabs.open("https://example.com", false);
        assert_eq!(tabs.active_tab().map(|tab| tab.id), Some(first));
        assert_eq!(tabs.active_tab().and_then(Tab::url), Some("https://example.com"));
    }

    #[test]
    fn back_and_forward_walk_the_history() {
        let mut tabs = Tabs::new();
        tabs.open("https://a.example", false);
        tabs.navigate_active("https://b.example");
        tabs.navigate_active("https://c.example");

        assert_eq!(tabs.back(), Some("https://b.example"));
        assert_eq!(tabs.back(), Some("https://a.example"));
        assert_eq!(tabs.back(), Some("https://a.example"));
        assert_eq!(tabs.forward(), Some("https://b.example"));
    }

    #[test]
    fn new_navigation_drops_forward_history() {
        let mut tabs = Tabs::new();
        tabs.open("https://a.example", false);
        tabs.navigate_active("https://b.example");
        tabs.back();
        tabs.navigate_active("https://c.example");

        assert_eq!(tabs.active_tab().and_then(Tab::url), Some("https://c.example"));
        assert!(!tabs.active_tab().unwrap().can_go_forward());
        assert_eq!(tabs.forward(), Some("https://c.example"));
    }

    #[test]
    fn revisiting_the_same_url_is_not_a_new_entry() {
        let mut tabs = Tabs::new();
        tabs.open("https://a.example", false);
        tabs.navigate_active("https://a.example");
        tabs.back();
        assert!(!tabs.active_tab().unwrap().can_go_back());
    }

    #[test]
    fn closing_the_active_tab_picks_a_neighbour() {
        let mut tabs = Tabs::new();
        let first = tabs.open("https://a.example", false);
        let second = tabs.open("https://b.example", false);
        tabs.close(second);

        assert_eq!(tabs.active_tab().map(|tab| tab.id), Some(first));
        assert_eq!(tabs.len(), 1);
    }

    #[test]
    fn closing_the_last_tab_leaves_nothing_active() {
        let mut tabs = Tabs::new();
        let only = tabs.open("https://a.example", false);
        tabs.close(only);
        assert!(tabs.is_empty());
        assert!(tabs.active_tab().is_none());
    }

    #[test]
    fn incognito_sweep_closes_only_incognito() {
        let mut tabs = Tabs::new();
        tabs.open("https://normal.example", false);
        tabs.open("https://secret.example", true);
        tabs.open("https://also-secret.example", true);

        tabs.close_incognito();

        assert_eq!(tabs.len(), 1);
        assert!(tabs.iter().all(|tab| !tab.incognito));
        assert!(tabs.active_tab().is_some());
    }

    #[test]
    fn activating_an_unknown_tab_fails() {
        let mut tabs = Tabs::new();
        let known = tabs.open("https://a.example", false);
        tabs.open("https://b.example", false);
        assert!(tabs.activate(known));
        assert!(!tabs.activate(TabId(999)));
    }
}
