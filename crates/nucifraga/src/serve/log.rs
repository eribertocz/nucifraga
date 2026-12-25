//! The lines of the log: each one is an object of JSON with the fields of OPS-2.3, and none else.

use std::io::{self, Write};
use std::sync::Arc;
use std::thread::Builder;

use nucifraga_contracts::{Identifier, Json, Object};
use nucifraga_ports::Clock;
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id};
use tracing::{Event, Level, Metadata, Subscriber};
use tracing_subscriber::Layer;
use tracing_subscriber::layer::{Context, SubscriberExt};
use tracing_subscriber::registry::{LookupSpan, Registry};

use super::queue::Queue;
use crate::broken::Broken;

/// What an event or a span may bring. The others are always there, and are put here.
const FIELDS: [&str; 4] = ["code", "message", "request_id", "trace_id"];

/// Writes what our crates say. What the libraries say is not ours: it may hold anything.
pub(super) struct Lines<W> {
    pub(super) form: Arc<Form>,
    /// Receives each line whole, with its end. Whoever says something waits for it.
    pub(super) write: W,
}

/// What every line has besides what it says.
pub(super) struct Form {
    pub(super) clock: Box<dyn Clock>,
    pub(super) replica: String,
}

impl Form {
    fn line(&self, level: &str, Fields(mut fields): Fields) -> String {
        for (name, value) in [
            ("level", level),
            ("replica", &self.replica),
            ("timestamp", self.clock.now().as_str()),
        ] {
            fields.push((name, value.to_owned()));
        }
        let members = fields.into_iter();
        let members = members.map(|(name, value)| (name.to_owned(), Json::Text(value)));
        // No span repeats what its event says.
        let line = Json::Object(Object::new(members.collect()).unwrap_or_default()).canonical();
        format!("{}\n", String::from_utf8_lossy(&line))
    }
}

/// Sends the log of the whole process to the standard output, which a thread of its own writes. `lost` is the text that says how
/// many lines were lost.
///
/// # Errors
///
/// Somebody receives it already, or the system gives no thread.
pub(super) fn begin(
    clock: Box<dyn Clock>,
    replica: &Identifier,
    lost: impl Fn(usize) -> String + Send + 'static,
) -> Result<Arc<Queue>, Broken> {
    let queue = Arc::new(Queue::new());
    let said = Arc::clone(&queue);
    let form = Arc::new(Form {
        clock,
        replica: replica.as_str().to_owned(),
    });
    let lines = Lines {
        form: Arc::clone(&form),
        write: move |line: &str| said.push(line),
    };
    let log = Registry::default().with(lines);
    tracing::subscriber::set_global_default(log).map_err(|_| Broken::Log)?;
    let written = Arc::clone(&queue);
    let told = move |count| form.line("warn", Fields(vec![("message", lost(count))]));
    let writer = Builder::new().spawn(move || written.write(write, told));
    writer.map_err(|_| Broken::System)?;
    Ok(queue)
}

fn write(line: &str) -> io::Result<()> {
    let mut screen = io::stdout().lock();
    screen.write_all(line.as_bytes())?;
    screen.flush()
}

impl<S, W> Layer<S> for Lines<W>
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    W: Fn(&str) + 'static,
{
    fn enabled(&self, metadata: &Metadata<'_>, _: Context<'_, S>) -> bool {
        metadata.target().starts_with("nucifraga")
    }

    fn on_new_span(&self, attributes: &Attributes<'_>, id: &Id, context: Context<'_, S>) {
        let mut fields = Fields::default();
        attributes.record(&mut fields);
        if let Some(span) = context.span(id) {
            span.extensions_mut().insert(fields);
        }
    }

    fn on_event(&self, event: &Event<'_>, context: Context<'_, S>) {
        let mut fields = Fields::default();
        event.record(&mut fields);
        for span in context.event_scope(event).into_iter().flatten() {
            if let Some(of_span) = span.extensions().get::<Fields>() {
                fields.0.extend(of_span.0.iter().cloned());
            }
        }
        let level = match *event.metadata().level() {
            Level::ERROR => "error",
            Level::WARN => "warn",
            _ => "info",
        };
        (self.write)(&self.form.line(level, fields));
    }
}

/// Names with their texts.
#[derive(Default)]
struct Fields(Vec<(&'static str, String)>);

impl Visit for Fields {
    fn record_str(&mut self, field: &Field, value: &str) {
        if let Some(name) = FIELDS.iter().find(|name| **name == field.name()) {
            self.0.push((name, value.to_owned()));
        }
    }

    /// All that we say is text.
    fn record_debug(&mut self, _: &Field, _: &dyn std::fmt::Debug) {}
}
