//! Regression tests for selectors that must not be wrapped in `:is()`.
//!
//! `:is()` does not accept pseudo-elements, so lightningcss only collapses a selector list into
//! `:is()` when none of the selectors contain one. Pseudo-elements that are hidden inside
//! non-standard functional pseudo-classes (Vue's `:deep()`, CSS Modules' `:global()` / `:local()`)
//! used to be missed, producing `:is(... ::before ...)`, which browsers drop entirely.

use lightningcss::stylesheet::{MinifyOptions, ParserOptions, PrinterOptions, StyleSheet};
use lightningcss::targets::{Browsers, Targets};

fn compile(css: &str, chrome: u32, css_modules: bool) -> String {
  let targets: Targets = Some(Browsers {
    chrome: Some(chrome << 16),
    ..Default::default()
  })
  .into();

  let mut stylesheet = StyleSheet::parse(
    css,
    ParserOptions {
      css_modules: if css_modules {
        Some(lightningcss::css_modules::Config::default())
      } else {
        None
      },
      ..Default::default()
    },
  )
  .unwrap();

  stylesheet
    .minify(MinifyOptions {
      targets,
      ..Default::default()
    })
    .unwrap();

  stylesheet
    .to_css(PrinterOptions {
      targets,
      ..Default::default()
    })
    .unwrap()
    .code
}

#[test]
fn pseudo_element_inside_deep_function() {
  let css = r#"[role="input"] :deep(input[type='search']::-webkit-search-cancel-button),
[role="input"] :deep(input[type='search']::-webkit-search-decoration) {
  display: none;
}"#;

  let res = compile(css, 98, false);
  assert!(
    !res.contains(":is("),
    "selectors containing a pseudo-element must not be wrapped in :is():\n{res}"
  );
}

#[test]
fn pseudo_element_inside_deep_function_with_pseudo_class() {
  // The incompatibility is caused by the `:has()` suffix, while the pseudo-element is still
  // hidden inside `:deep()`.
  let css = r#"[role="input"] :deep(input::-webkit-foo-button):has(+ p),
[role="input"] :deep(input::-webkit-bar-button):has(+ p) {
  display: none;
}"#;

  let res = compile(css, 98, false);
  assert!(
    !res.contains(":is("),
    "selectors containing a pseudo-element must not be wrapped in :is():\n{res}"
  );
}

#[test]
fn pseudo_element_inside_global_function() {
  let css = r#":global(.line:before),
:global(.highlighted-line:before) {
  content: counter(line);
}"#;

  let res = compile(css, 98, true);
  assert!(
    !res.contains(":is("),
    "selectors containing a pseudo-element must not be wrapped in :is():\n{res}"
  );
}

#[test]
fn legacy_single_colon_pseudo_element_inside_deep_function() {
  let css = r#".a :deep(.b:before),
.a :deep(.c:after) {
  color: red;
}"#;

  let res = compile(css, 98, false);
  assert!(
    !res.contains(":is("),
    "selectors containing a pseudo-element must not be wrapped in :is():\n{res}"
  );
}

#[test]
fn pseudo_class_inside_deep_function_can_still_use_is() {
  // Only pseudo-elements make `:is()` invalid, so selectors that merely contain a pseudo-class
  // inside a functional pseudo-class should still be collapsed.
  let css = r#":deep(.a:hover),
:deep(.b:focus) {
  color: red;
}"#;

  let res = compile(css, 98, false);
  assert!(
    res.contains(":is("),
    "selectors without pseudo-elements should still be wrapped in :is():\n{res}"
  );
}
