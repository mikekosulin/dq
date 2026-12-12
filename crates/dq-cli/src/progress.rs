use dq_app::Progress;
use indicatif::{HumanBytes, ProgressBar, ProgressDrawTarget, ProgressStyle};
use std::io::IsTerminal;
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Default)]
struct State {
    prefix: String,
    count: Option<(usize, usize)>,
    stage: Option<String>,
    bar: Option<ProgressBar>,
}

#[derive(Clone)]
pub struct Status {
    tty: bool,
    state: Arc<Mutex<State>>,
}

const SPIN: &str = "{spinner:.cyan} {prefix:.bold}{msg} {elapsed:.dim}";
const LOADED: &str = "{spinner:.cyan} {prefix:.bold}{msg} {bytes} {elapsed:.dim}";
const BYTES: &str = "{spinner:.cyan} {prefix:.bold}{msg} {bar:24.cyan/blue} {bytes}/{total_bytes} {eta:.dim}";
const COUNT: &str = "{spinner:.cyan} {prefix:.bold}{msg} {bar:24.cyan/blue} {pos}/{len} {eta:.dim}";

impl Status {
    pub fn new() -> Self {
        Self { tty: std::io::stderr().is_terminal(), state: Arc::default() }
    }

    pub fn count(&self, n: usize, total: usize) {
        self.state.lock().unwrap().count = Some((n, total));
    }

    pub fn println(&self, line: impl AsRef<str>) {
        match &self.state.lock().unwrap().bar {
            Some(bar) => bar.suspend(|| println!("{}", line.as_ref())),
            None => println!("{}", line.as_ref()),
        }
    }

    pub fn finish(&self) {
        if let Some(bar) = self.state.lock().unwrap().bar.take() {
            bar.finish_and_clear();
        }
    }

    pub fn sink(&self) -> impl Fn(Progress) + Send + Sync + 'static {
        let me = self.clone();
        move |p| me.on(p)
    }

    fn on(&self, p: Progress) {
        let mut st = self.state.lock().unwrap();
        let (stage, template, text) = match &p {
            Progress::Docset { id, n, total } => {
                let (n, total) = match st.count {
                    Some(c) if *total == 1 => c,
                    _ => (*n, *total),
                };
                st.prefix = if total > 1 { format!("[{n}/{total}] {id}: ") } else { format!("{id}: ") };
                st.stage = None;
                return;
            }
            Progress::Catalog => ("catalog".into(), SPIN, "Downloading the DevDocs catalog".into()),
            Progress::Download { file, total, .. } => {
                let size = total.map(|t| format!(" ({})", HumanBytes(t))).unwrap_or_default();
                let template = if total.is_some() { BYTES } else { LOADED };
                (format!("download {file}"), template, format!("downloading {file}{size}"))
            }
            Progress::Parse => ("parse".into(), SPIN, "converting pages".into()),
            Progress::Index { chunks } => ("index".into(), SPIN, format!("indexing {chunks} sections")),
            Progress::Embed { total, .. } => {
                ("embed".into(), COUNT, format!("building vectors for {total} sections"))
            }
            Progress::Pages { total, .. } => ("pages".into(), COUNT, format!("downloading {total} pages")),
        };
        let prefix = if matches!(p, Progress::Catalog) { String::new() } else { st.prefix.clone() };
        if st.stage.as_deref() != Some(stage.as_str()) {
            st.stage = Some(stage);
            if !self.tty {
                eprintln!("{prefix}{text}");
                return;
            }
            let bar = ProgressBar::with_draw_target(None, ProgressDrawTarget::hidden())
                .with_style(ProgressStyle::with_template(template).unwrap())
                .with_prefix(prefix)
                .with_message(text.split(" (").next().unwrap_or(&text).to_string());
            set(&bar, &p);
            bar.set_draw_target(ProgressDrawTarget::stderr());
            bar.enable_steady_tick(Duration::from_millis(100));
            if let Some(old) = st.bar.replace(bar) {
                old.finish_and_clear();
            }
        } else if let Some(bar) = &st.bar {
            set(bar, &p);
        }
    }
}

fn set(bar: &ProgressBar, p: &Progress) {
    match *p {
        Progress::Download { done, total, .. } => {
            if let Some(t) = total {
                bar.set_length(t);
            }
            bar.set_position(done);
        }
        Progress::Embed { done, total } | Progress::Pages { done, total } => {
            bar.set_length(total as u64);
            bar.set_position(done as u64);
        }
        _ => {}
    }
}
