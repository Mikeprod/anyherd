use super::*;

mod builtin_tests;
mod check_tests;
mod plural_tests;
mod section_tests;
mod steps_tests;

fn defs(list: &[(&str, &str)]) -> Vec<PropertyDef> {
    list.iter().map(|(k, f)| PropertyDef::new(k, f)).collect()
}

fn step_defs() -> (Vec<PropertyDef>, Vec<PropertyDef>) {
    (
        defs(&[("done", "checkbox"), ("due", "date")]),
        defs(&[("done", "checkbox")]),
    )
}
