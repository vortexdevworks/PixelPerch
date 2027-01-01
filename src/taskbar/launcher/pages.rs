//! Start's pages of pins: as many as wanted, each with its own name. The
//! first page is `start_pinned`; `start_pages` keeps the names and the rest.

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Page {
    /// Empty: never renamed (only the first page).
    pub name: String,
    pub pins: Vec<String>,
}

/// The pages: the first has `first`, its name is `saved[0][0]`; each later
/// line of `saved` is a name and then its pins.
pub fn load(first: Vec<String>, saved: &[Vec<String>]) -> Vec<Page> {
    let name = saved.first().and_then(|l| l.first()).cloned().unwrap_or_default();
    let mut out = vec![Page { name, pins: first }];
    out.extend(saved.iter().skip(1).map(|l| Page { name: l.first().cloned().unwrap_or_default(), pins: l.iter().skip(1).cloned().collect() }));
    out
}

/// What `start_pages` keeps of them.
pub fn save(pages: &[Page]) -> Vec<Vec<String>> {
    let line = |(i, p): (usize, &Page)| {
        let mut l = vec![p.name.clone()];
        if i > 0 {
            l.extend(p.pins.iter().cloned());
        }
        l
    };
    pages.iter().enumerate().map(line).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_come_back_as_they_were_saved() {
        let s = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let pages = vec![Page { name: "Ana".into(), pins: s(&["a"]) }, Page { name: "İş".into(), pins: s(&["b", "c"]) }, Page { name: "Boş".into(), pins: vec![] }];
        assert_eq!(load(s(&["a"]), &save(&pages)), pages);
        assert_eq!(load(s(&["a"]), &[]), [Page { name: String::new(), pins: s(&["a"]) }]);
    }
}
