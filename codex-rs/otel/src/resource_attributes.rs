use opentelemetry::KeyValue;
use opentelemetry_semantic_conventions as semconv;
use std::collections::BTreeMap;
use std::collections::HashSet;

pub(crate) const ENV_ATTRIBUTE: &str = "env";
pub(crate) const HOST_NAME_ATTRIBUTE: &str = "host.name";

pub(crate) fn build_resource_attributes(
    service_version: &str,
    environment: &str,
    additional_attributes: &BTreeMap<String, String>,
    extra_attributes: impl IntoIterator<Item = KeyValue>,
) -> Vec<KeyValue> {
    let mut attributes = vec![
        KeyValue::new(
            semconv::attribute::SERVICE_VERSION,
            service_version.to_string(),
        ),
        KeyValue::new(ENV_ATTRIBUTE, environment.to_string()),
    ];
    attributes.extend(extra_attributes);

    let mut seen = HashSet::from([
        semconv::attribute::SERVICE_NAME.to_string(),
        semconv::attribute::SERVICE_VERSION.to_string(),
        ENV_ATTRIBUTE.to_string(),
    ]);
    seen.extend(
        attributes
            .iter()
            .map(|attribute| attribute.key.as_str().to_string()),
    );

    attributes.extend(
        additional_attributes
            .iter()
            .filter(|(key, _)| !seen.contains(key.as_str()))
            .map(|(key, value)| KeyValue::new(key.clone(), value.clone())),
    );

    attributes
}
