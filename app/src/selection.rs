use crate::model::{Catalog, Product, Route, Selection};

pub const DEFAULT_APPS: [&str; 3] = ["Word", "Excel", "PowerPoint"];

pub fn product_of<'a>(catalog: &'a Catalog, key: &str) -> &'a Product {
    catalog.products.iter().find(|product| product.key == key).unwrap_or(&catalog.products[0])
}

/// The apps the user may pick: the edition's, or none when Microsoft installs the whole suite.
pub fn pickable_apps(catalog: &Catalog, selection: &Selection) -> Vec<String> {
    if product_of(catalog, &selection.product).route == Route::C2r {
        return Vec::new();
    }
    catalog.editions.iter().find(|edition| edition.key == selection.edition).map(|edition| edition.apps.clone()).unwrap_or_default()
}

pub fn add_on_available(catalog: &Catalog, add_on: &str, product: &str) -> bool {
    catalog.add_ons.iter().any(|candidate| candidate.key == add_on && candidate.products.iter().any(|key| key == product))
}

/// Keeps only what the chosen product and edition really include.
pub fn adjust(catalog: &Catalog, selection: Selection) -> Selection {
    let product = product_of(catalog, &selection.product);
    let edition = if product.editions.contains(&selection.edition) { selection.edition.clone() } else { product.editions.first().cloned().unwrap_or_default() };
    let fitted = Selection { product: product.key.clone(), edition, ..selection.clone() };
    let pickable = pickable_apps(catalog, &fitted);
    let kept: Vec<String> = selection.apps.iter().filter(|app| pickable.contains(app)).cloned().collect();
    let apps = match (pickable.is_empty(), kept.is_empty()) {
        (true, _) => selection.apps.clone(),
        (false, false) => kept,
        (false, true) => pickable.iter().take(DEFAULT_APPS.len()).cloned().collect(),
    };
    let add_ons = selection.add_ons.iter().filter(|add_on| add_on_available(catalog, add_on, &product.key)).cloned().collect();
    Selection { apps, add_ons, ..fitted }
}

fn name_of<'a>(key: &str, mut list: impl Iterator<Item = (&'a String, &'a String)>) -> String {
    list.find(|(candidate, _)| *candidate == key).map_or_else(|| key.to_string(), |(_, name)| name.clone())
}

pub fn edition_name(catalog: &Catalog, key: &str) -> String {
    name_of(key, catalog.editions.iter().map(|edition| (&edition.key, &edition.name)))
}

/// The names of the apps and add-ons ticked, in the order they are shown.
pub fn chosen_names(catalog: &Catalog, selection: &Selection) -> Vec<String> {
    let apps = selection.apps.iter().map(|key| name_of(key, catalog.apps.iter().map(|app| (&app.key, &app.name))));
    let add_ons = selection.add_ons.iter().map(|key| name_of(key, catalog.add_ons.iter().map(|add_on| (&add_on.key, &add_on.name))));
    apps.chain(add_ons).collect()
}

/// Whether a version runs on the Windows build the engine reported, like 26100.4351.
pub fn fits_machine(product: &Product, build: &str) -> bool {
    build.split('.').next().and_then(|major| major.parse::<u32>().ok()).is_some_and(|major| major >= product.minimum_build)
}

pub fn download_size_gb(catalog: &Catalog, selection: &Selection) -> f64 {
    product_of(catalog, &selection.product).weight_gb + selection.add_ons.len() as f64 * catalog.add_on_weight_gb
}

/// The Office language matching the system, or the catalog's first.
pub fn office_language_for(catalog: &Catalog, system_tags: &[String]) -> String {
    system_tags.iter().map(|tag| tag.to_lowercase()).find(|tag| catalog.languages.contains(tag)).unwrap_or_else(|| catalog.languages[0].clone())
}

pub fn toggle(list: &[String], item: &str) -> Vec<String> {
    if list.iter().any(|entry| entry == item) {
        list.iter().filter(|entry| *entry != item).cloned().collect()
    } else {
        list.iter().cloned().chain(std::iter::once(item.to_string())).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{AddOn, Edition};

    fn product(key: &str, route: Route, editions: &[&str]) -> Product {
        Product {
            key: key.into(),
            name: format!("Office {key}"),
            abbreviation: key.into(),
            color: "#000000".into(),
            route,
            channel: String::new(),
            weight_gb: 4.0,
            minimum_build: 19044,
            editions: editions.iter().map(|edition| edition.to_string()).collect(),
        }
    }

    fn catalog() -> Catalog {
        Catalog {
            products: vec![product("2024", Route::Odt, &["ProPlus", "Home"]), product("2013", Route::C2r, &["Suite"])],
            editions: vec![
                Edition { key: "ProPlus".into(), name: "Pro Plus".into(), apps: ["Word", "Excel", "PowerPoint", "Outlook"].map(String::from).to_vec() },
                Edition { key: "Home".into(), name: "Home".into(), apps: ["Word", "Excel"].map(String::from).to_vec() },
            ],
            apps: Vec::new(),
            add_ons: vec![AddOn { key: "Visio".into(), name: "Visio".into(), abbreviation: "V".into(), color: String::new(), products: vec!["2024".into()] }],
            add_on_weight_gb: 1.5,
            languages: vec!["es-es".into(), "en-us".into()],
            minimum_free_gb: 10.0,
            work_folder: String::new(),
        }
    }

    fn selection(product: &str, edition: &str, apps: &[&str], add_ons: &[&str]) -> Selection {
        Selection {
            product: product.into(),
            edition: edition.into(),
            language: "es-es".into(),
            bits: "64".into(),
            apps: apps.iter().map(|app| app.to_string()).collect(),
            add_ons: add_ons.iter().map(|add_on| add_on.to_string()).collect(),
        }
    }

    #[test]
    fn adjust_keeps_only_what_the_edition_includes() {
        let adjusted = adjust(&catalog(), selection("2024", "Home", &["Word", "PowerPoint"], &["Visio"]));
        assert_eq!(adjusted.apps, vec!["Word"]);
        assert_eq!(adjusted.add_ons, vec!["Visio"]);
    }

    #[test]
    fn adjust_falls_back_to_the_first_edition_and_default_apps() {
        let adjusted = adjust(&catalog(), selection("2024", "Missing", &["Access"], &[]));
        assert_eq!(adjusted.edition, "ProPlus");
        assert_eq!(adjusted.apps, vec!["Word", "Excel", "PowerPoint"]);
    }

    #[test]
    fn a_whole_suite_keeps_the_choice_and_drops_add_ons_it_lacks() {
        let adjusted = adjust(&catalog(), selection("2013", "", &["Word"], &["Visio"]));
        assert_eq!(adjusted.edition, "Suite");
        assert_eq!(adjusted.apps, vec!["Word"]);
        assert!(adjusted.add_ons.is_empty());
        assert!(pickable_apps(&catalog(), &adjusted).is_empty());
    }

    #[test]
    fn sizes_builds_languages_and_toggles() {
        let catalog = catalog();
        assert_eq!(download_size_gb(&catalog, &selection("2024", "ProPlus", &[], &["Visio"])), 5.5);
        assert!(fits_machine(&catalog.products[0], "26100.4351"));
        assert!(!fits_machine(&catalog.products[0], "17763.1"));
        assert_eq!(office_language_for(&catalog, &["EN-US".into()]), "en-us");
        assert_eq!(office_language_for(&catalog, &["de-de".into()]), "es-es");
        assert_eq!(toggle(&["Word".into()], "Excel"), vec!["Word", "Excel"]);
        assert_eq!(toggle(&["Word".into(), "Excel".into()], "Word"), vec!["Excel"]);
    }
}
