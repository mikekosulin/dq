use dq_app::{App, InstallReport, Progress, Remote, UpdateReport};
use dq_core::DocsetId;
use dq_ingest_devdocs::Catalog;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use tokio::task::JoinHandle;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Job {
    Catalog { refresh: bool },
    Install(String),
    Update,
    Remove(DocsetId),
    Semantic(bool),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Activity {
    Queued,
    Downloading(Option<f64>, u64),
    Indexing,
    Removing,
}

#[derive(Debug)]
pub enum Done {
    Catalog(Catalog),
    Installed(InstallReport),
    Updated(UpdateReport),
    Removed(DocsetId),
    Semantic(bool),
}

impl Job {
    fn label(&self) -> String {
        match self {
            Job::Catalog { .. } => "Loading the DevDocs catalog".into(),
            Job::Install(name) => format!("Installing {name}"),
            Job::Update => "Updating docsets".into(),
            Job::Remove(id) => format!("Removing {id}"),
            Job::Semantic(true) => "Turning on semantic search".into(),
            Job::Semantic(false) => "Turning off semantic search".into(),
        }
    }

    async fn run(self, app: Arc<App>, remote: Remote) -> anyhow::Result<Done> {
        Ok(match self {
            Job::Catalog { refresh } => Done::Catalog(app.catalog(&remote, refresh).await?),
            Job::Install(name) => Done::Installed(app.install(&remote, &name).await?),
            Job::Update => Done::Updated(app.update(&remote).await?),
            Job::Remove(id) => {
                app.remove(&id).await?;
                Done::Removed(id)
            }
            Job::Semantic(true) => {
                app.enable_semantic(&remote, &dq_embed::default_model()).await?;
                Done::Semantic(true)
            }
            Job::Semantic(false) => {
                app.disable_semantic()?;
                Done::Semantic(false)
            }
        })
    }
}

pub struct Jobs {
    remote: Remote,
    queue: VecDeque<Job>,
    running: Option<(Job, JoinHandle<anyhow::Result<Done>>)>,
    progress: Arc<Mutex<Option<Progress>>>,
}

impl Jobs {
    pub fn new(remote: Remote) -> Self {
        Self { remote, queue: VecDeque::new(), running: None, progress: Arc::default() }
    }

    pub fn attach(&self, app: &App) {
        let slot = self.progress.clone();
        app.set_progress(move |p| *slot.lock().unwrap() = Some(p));
    }

    pub fn push(&mut self, job: Job) {
        let busy = self.running.as_ref().is_some_and(|(j, _)| *j == job);
        if !busy && !self.queue.contains(&job) {
            self.queue.push_back(job);
        }
    }

    pub fn is_idle(&self) -> bool {
        self.running.is_none() && self.queue.is_empty()
    }

    pub fn queued(&self) -> impl Iterator<Item = &Job> {
        self.running.iter().map(|(j, _)| j).chain(&self.queue)
    }

    fn start(&mut self, app: &Arc<App>) {
        if self.running.is_none()
            && let Some(job) = self.queue.pop_front()
        {
            *self.progress.lock().unwrap() = None;
            let task = tokio::spawn(job.clone().run(app.clone(), self.remote.clone()));
            self.running = Some((job, task));
        }
    }

    pub async fn poll(&mut self, app: &Arc<App>) -> Option<anyhow::Result<Done>> {
        self.start(app);
        if !self.running.as_ref()?.1.is_finished() {
            return None;
        }
        self.finish(app).await
    }

    pub async fn next(&mut self, app: &Arc<App>) -> Option<anyhow::Result<Done>> {
        self.start(app);
        self.finish(app).await
    }

    async fn finish(&mut self, app: &Arc<App>) -> Option<anyhow::Result<Done>> {
        let (_, task) = self.running.take()?;
        let done = task.await.map_err(anyhow::Error::from).and_then(|r| r);
        self.start(app);
        Some(done)
    }

    pub fn activity(&self, slug: &str) -> Option<Activity> {
        if let Some((job, _)) = &self.running {
            let mine = match job {
                Job::Install(s) => s == slug,
                Job::Remove(id) => id.as_str() == slug,
                _ => false,
            };
            if mine {
                return Some(match (job, self.progress.lock().unwrap().clone()) {
                    (Job::Remove(_), _) => Activity::Removing,
                    (_, Some(Progress::Download { file, done, total })) if file == "db.json" => {
                        Activity::Downloading(total.filter(|t| *t > 0).map(|t| done as f64 / t as f64), done)
                    }
                    (_, Some(Progress::Parse | Progress::Index { .. } | Progress::Embed { .. })) => {
                        Activity::Indexing
                    }
                    _ => Activity::Downloading(Some(0.0), 0),
                });
            }
        }
        self.queue
            .iter()
            .any(|j| {
                matches!(j, Job::Install(s) if s == slug)
                    || matches!(j, Job::Remove(id) if id.as_str() == slug)
            })
            .then_some(Activity::Queued)
    }

    pub fn ratio(&self) -> Option<f64> {
        match self.progress.lock().unwrap().clone()? {
            Progress::Download { done, total: Some(t), .. } if t > 0 => Some(done as f64 / t as f64),
            Progress::Embed { done, total } if total > 0 => Some(done as f64 / total as f64),
            _ => None,
        }
    }

    pub fn waiting(&self) -> usize {
        self.queue.len()
    }

    pub fn status(&self) -> Option<String> {
        let (job, _) = self.running.as_ref()?;
        let mut line = job.label();
        let detail = match self.progress.lock().unwrap().clone() {
            Some(Progress::Catalog) => Some("downloading the catalog".to_string()),
            Some(Progress::Docset { id, .. }) if !matches!(job, Job::Install(_)) => Some(id.to_string()),
            Some(Progress::Download { file, done, total: Some(t) }) if t > 0 => {
                Some(format!("downloading {file} {}% ({})", done * 100 / t, mb(t)))
            }
            Some(Progress::Download { file, done, .. }) => Some(format!("downloading {file} {}", mb(done))),
            Some(Progress::Parse) => Some("converting pages".into()),
            Some(Progress::Index { chunks }) => Some(format!("indexing {chunks} sections")),
            Some(Progress::Embed { done, total }) => Some(format!("building vectors {done}/{total}")),
            Some(Progress::Pages { done, total }) => Some(format!("downloading pages {done}/{total}")),
            _ => None,
        };
        if let Some(d) = detail {
            line.push_str(": ");
            line.push_str(&d);
        }
        Some(line)
    }
}

fn mb(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / 1_000_000.0)
}
