use fluent_bundle::{FluentResource, concurrent::FluentBundle};

pub type Bundle = FluentBundle<FluentResource>;

pub fn load(code: &str, source: &str) -> Bundle {
    let resource = FluentResource::try_new(source.to_owned()).expect("valid FocusTime locale file");
    let mut bundle = Bundle::new_concurrent(vec![code.parse().expect("valid locale code")]);
    bundle
        .add_resource(resource)
        .expect("unique translation keys");
    bundle.add_builtins().expect("Fluent builtins");
    bundle
}
