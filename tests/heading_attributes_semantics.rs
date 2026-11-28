use dprint_plugin_markdown::configuration::*;
use dprint_plugin_markdown::*;
use pulldown_cmark::{Event, Options, Parser};

fn assert_semantically_equivalent(input: &str, config: &Configuration) {
  let formatted = format_text(input, config, |_, _, _| Ok(None))
    .unwrap()
    .unwrap_or_else(|| input.to_string());
  let original_events = normalized_events(input);
  let formatted_events = normalized_events(&formatted);
  let first_difference = original_events
    .iter()
    .zip(&formatted_events)
    .position(|(original, formatted)| original != formatted)
    .unwrap_or(original_events.len().min(formatted_events.len()));

  assert_eq!(
    original_events,
    formatted_events,
    "Markdown semantics changed.\nInput:\n{input}\nFormatted output:\n{formatted}\n\
     First differing event at index {first_difference}.\n\
     Original event: {:?}\nFormatted event: {:?}",
    original_events.get(first_difference),
    formatted_events.get(first_difference),
  );
}

fn normalized_events(markdown: &str) -> Vec<Event<'_>> {
  let mut events = Vec::new();
  for event in Parser::new_ext(markdown, Options::ENABLE_HEADING_ATTRIBUTES) {
    let event = match event {
      Event::SoftBreak => Event::Text(" ".into()),
      event => event,
    };
    if let Event::Text(text) = event {
      if let Some(Event::Text(previous)) = events.last_mut() {
        let mut merged = previous.to_string();
        merged.push_str(&text);
        *previous = merged.into();
      } else {
        events.push(Event::Text(text));
      }
    } else {
      events.push(event);
    }
  }
  events
}

fn setext_config() -> Configuration {
  ConfigurationBuilder::new()
    .heading_kind(HeadingKind::Setext)
    .text_wrap(TextWrap::Always)
    .line_width(40)
    .build()
}

#[test]
fn preserves_single_id_and_class() {
  assert_semantically_equivalent("# Heading {#my-id .class-one}", &ConfigurationBuilder::new().build());
}

#[test]
fn preserves_duplicate_ids_classes_and_custom_attributes() {
  assert_semantically_equivalent(
    "# Heading {#one #two .a .a key=value}",
    &ConfigurationBuilder::new().build(),
  );
}

#[test]
fn preserves_wrapped_setext_attributes() {
  assert_semantically_equivalent(
    "# Heading text here {#my-id .class-one .class-two .class-three}",
    &setext_config(),
  );
}

#[test]
fn does_not_promote_multiline_brace_text_to_classes() {
  assert_semantically_equivalent("Heading {.foo\n.bar}\n===", &ConfigurationBuilder::new().build());
}

#[test]
fn does_not_extract_attributes_before_atx_closing_hashes() {
  assert_semantically_equivalent("#### Heading {#id} ####", &ConfigurationBuilder::new().build());
}

#[test]
fn preserves_rich_inline_content_before_attributes() {
  assert_semantically_equivalent("# Short words and then **bold text** {#my-id}", &setext_config());
}

#[test]
fn preserves_setext_attributes_on_own_line() {
  assert_semantically_equivalent("First Setext line\nSecond Setext line\n{#my-id}\n==", &setext_config());
}

#[test]
fn preserves_heading_without_attributes() {
  assert_semantically_equivalent("# Heading without attributes", &ConfigurationBuilder::new().build());
}
