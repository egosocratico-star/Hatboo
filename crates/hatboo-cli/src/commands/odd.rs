//! Organic-Driven Development (ODD) for Hatboo.
//!
//! ODD scales the amount of process to the real size, uncertainty and risk of a
//! change. Small, understood work runs inline with no artifacts at all. Only
//! work that cannot be resumed from the original request plus `git diff` gets a
//! single persistent feature document.
//!
//! The three rules this module encodes:
//!
//! 1. **A question is not authorization to edit.** Questions, review requests
//!    and proposal requests stay read-only until the user asks for a change.
//! 2. **Size is understanding, risk and resumability — never file count.** A
//!    mechanical rename across 80 files is small; a one-line change to invoice
//!    rounding is large because the reasoning cannot be recovered from the diff.
//! 3. **One feature document, not an artifact pipeline.** Large work gets
//!    exactly one file, `odd/tasks/<feature>.md`, holding the user's literal
//!    wording as numbered specs (`S1`, `S2`, …), tasks linked to those specs,
//!    and an append-only log where `L1` is always the original request.
//!
//! Documents are passed to subagents **by reference** (the path), never
//! paraphrased: every paraphrase is a game of telephone.

use anyhow::{bail, Context, Result};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Directory, relative to the project root, holding feature documents.
pub const ODD_TASKS_DIR: &str = "odd/tasks";

/// Environment variable overriding the ODD root directory.
pub const ODD_DIR_ENV: &str = "HATBOO_ODD_DIR";

/// Environment variable that disables ODD system prompt injection.
pub const ODD_ENABLED_ENV: &str = "HATBOO_ODD";

// ---------------------------------------------------------------------------
// Authorization
// ---------------------------------------------------------------------------

/// What a user request authorizes.
///
/// This is ODD step 1. Everything except [`Intent::Implement`] is read-only:
/// the agent may inspect, explain and propose, but must not modify files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Intent {
    /// Asking for information. Read-only.
    Question,
    /// Asking for a review or audit of existing code. Read-only.
    Review,
    /// Asking for a proposal, plan or design. Read-only.
    Proposal,
    /// An imperative that authorizes changing code.
    Implement,
    /// No reliable signal either way.
    Ambiguous,
}

impl Intent {
    /// Whether this intent authorizes modifying files.
    pub fn authorizes_edits(self) -> bool {
        matches!(self, Intent::Implement)
    }

    /// Human-readable label, used in CLI output.
    pub fn label(self) -> &'static str {
        match self {
            Intent::Question => "question",
            Intent::Review => "review",
            Intent::Proposal => "proposal",
            Intent::Implement => "implement",
            Intent::Ambiguous => "ambiguous",
        }
    }
}

// ---------------------------------------------------------------------------
// Sizing
// ---------------------------------------------------------------------------

/// How much process a change deserves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Size {
    /// Understood, contained risk, resumable from request + `git diff`.
    /// Runs inline: no document, no subagents.
    Small,
    /// Cannot be resumed from the diff alone. Gets one feature document
    /// written **before** any code changes.
    Large,
}

impl Size {
    /// Human-readable label, used in CLI output.
    pub fn label(self) -> &'static str {
        match self {
            Size::Small => "small",
            Size::Large => "large",
        }
    }
}

/// The full ODD classification of a request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Classification {
    /// What the request authorizes.
    pub intent: Intent,
    /// How much process it deserves.
    pub size: Size,
    /// Why each decision was reached, in the order the signals were found.
    pub reasons: Vec<String>,
}

impl Classification {
    /// Whether a feature document must be created before editing.
    pub fn needs_feature_doc(&self) -> bool {
        self.size == Size::Large
    }
}

// ---------------------------------------------------------------------------
// Text helpers
// ---------------------------------------------------------------------------

/// Lowercases and replaces every non-alphanumeric character with a space,
/// collapsing runs so word-boundary matching stays reliable.
///
/// This makes matching work across Spanish punctuation, accents and opening
/// question marks: `«¿Puedes añadirlo?»` becomes `" puedes añadirlo "`.
/// The result always starts and ends with exactly one space.
fn normalize(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push(' ');
    for ch in text.chars() {
        if ch.is_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if !out.ends_with(' ') {
            out.push(' ');
        }
    }
    if !out.ends_with(' ') {
        out.push(' ');
    }
    out
}

/// Whether `needle` appears as a whole word in `haystack`.
///
/// `haystack` must already be normalized. Prevents `add` from matching inside
/// `address`, and `haz` from matching inside `hazlo` only when both are listed.
fn has_word(normalized: &str, needle: &str) -> bool {
    normalized.contains(&format!(" {} ", needle))
}

/// Whether any of `needles` appears as a whole word.
fn has_any_word<'a>(normalized: &str, needles: &[&'a str]) -> Option<&'a str> {
    needles
        .iter()
        .copied()
        .find(|needle| has_word(normalized, needle))
}

/// Counts how many distinct words from `needles` appear.
fn count_words(normalized: &str, needles: &[&str]) -> usize {
    needles
        .iter()
        .filter(|needle| has_word(normalized, needle))
        .count()
}

fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

// ---------------------------------------------------------------------------
// Signal tables
// ---------------------------------------------------------------------------

/// Words that mark a request as asking for information.
const QUESTION_WORDS: &[&str] = &[
    // Spanish
    "qué",
    "que",
    "cómo",
    "como",
    "por qué",
    "cuándo",
    "cuando",
    "dónde",
    "donde",
    "quién",
    "quien",
    "cuál",
    "cual",
    "cuánto",
    "cuanto",
    "explícame",
    "explicame",
    "dime",
    "cuéntame",
    "cuentame",
    "muéstrame",
    "muestrame",
    "significa",
    // English
    "what",
    "how",
    "why",
    "when",
    "where",
    "who",
    "which",
    "explain",
    "describe",
    "tell",
];

/// Words that mark a request as asking for a review.
const REVIEW_WORDS: &[&str] = &[
    "revisa",
    "revisar",
    "revisión",
    "revision",
    "audita",
    "auditar",
    "auditoría",
    "auditoria",
    "analiza",
    "analizar",
    "análisis",
    "analisis",
    "evalúa",
    "evalua",
    "evaluar",
    "opina",
    "review",
    "audit",
    "analyze",
    "analyse",
    "evaluate",
    "inspect",
    "check",
];

/// Words that mark a request as asking for a proposal or design.
const PROPOSAL_WORDS: &[&str] = &[
    "propón",
    "propon",
    "propuesta",
    "sugiere",
    "sugerir",
    "sugerencia",
    "planifica",
    "planificar",
    "diseña",
    "disena",
    "diseñar",
    "disenar",
    "arquitectura",
    "propone",
    "propose",
    "suggest",
    "design",
    "plan",
    "roadmap",
    "strategy",
];

/// Imperative verbs that authorize changing code.
///
/// Spanish infinitives are listed alongside the imperative forms because
/// "puedes añadir X" is a polite imperative, not a question.
const IMPLEMENT_WORDS: &[&str] = &[
    // Spanish, imperative
    "añade",
    "anade",
    "agrega",
    "crea",
    "implementa",
    "arregla",
    "corrige",
    "elimina",
    "borra",
    "refactoriza",
    "cambia",
    "actualiza",
    "mejora",
    "optimiza",
    "renombra",
    "mueve",
    "escribe",
    "haz",
    "hazlo",
    "dale",
    "integra",
    "instala",
    "sube",
    "publica",
    "compila",
    "ejecuta",
    "aplica",
    "cierra",
    "abre",
    "conecta",
    "divide",
    // Spanish, infinitive
    "añadir",
    "anadir",
    "agregar",
    "crear",
    "implementar",
    "arreglar",
    "corregir",
    "eliminar",
    "borrar",
    "refactorizar",
    "cambiar",
    "actualizar",
    "mejorar",
    "optimizar",
    "renombrar",
    "mover",
    "escribir",
    "hacer",
    "integrar",
    "instalar",
    "subir",
    "publicar",
    "compilar",
    "ejecutar",
    "aplicar",
    "cerrar",
    "abrir",
    "conectar",
    "dividir",
    // English
    "add",
    "create",
    "implement",
    "fix",
    "remove",
    "delete",
    "refactor",
    "change",
    "update",
    "improve",
    "optimize",
    "rename",
    "move",
    "write",
    "make",
    "build",
    "install",
    "push",
    "publish",
    "compile",
    "run",
    "apply",
    "integrate",
    "enable",
    "disable",
];

/// Short acknowledgements that authorize proceeding with a pending change.
const CONFIRM_WORDS: &[&str] = &[
    "sí",
    "si",
    "ok",
    "okay",
    "vale",
    "adelante",
    "procede",
    "continúa",
    "continua",
    "yes",
    "go",
    "proceed",
    "do",
];

/// Signals that work spans sessions and therefore cannot be resumed from a diff.
const MULTI_SESSION_WORDS: &[&str] = &[
    "mañana",
    "manana",
    "sesión",
    "sesion",
    "sesiones",
    "retoma",
    "retomar",
    "resume",
    "resumir",
    "continuar",
    "luego",
    "después",
    "despues",
    "fase",
    "fases",
    "etapa",
    "etapas",
    "tomorrow",
    "session",
    "sessions",
    "resume",
    "continue",
    "later",
    "phase",
    "phases",
    "stage",
    "roadmap",
];

/// Signals that work involves waiting on something external.
const EXTERNAL_WAIT_WORDS: &[&str] = &[
    "espera",
    "esperar",
    "depende",
    "dependencia",
    "equipo",
    "despliegue",
    "deploy",
    "aprobación",
    "aprobacion",
    "revisión",
    "externo",
    "wait",
    "waiting",
    "depends",
    "dependency",
    "team",
    "deployment",
    "approval",
    "external",
];

/// Domains where being wrong is expensive. ODD raises the process level here
/// even when the diff looks tiny.
const HIGH_RISK_WORDS: &[&str] = &[
    // Money
    "dinero",
    "pago",
    "pagos",
    "factura",
    "facturación",
    "facturacion",
    "precio",
    "moneda",
    "importe",
    "redondeo",
    "money",
    "payment",
    "payments",
    "invoice",
    "billing",
    "price",
    "currency",
    "amount",
    "rounding",
    // Permissions and credentials
    "permiso",
    "permisos",
    "autenticación",
    "autenticacion",
    "login",
    "credencial",
    "credenciales",
    "secreto",
    "secretos",
    "token",
    "tokens",
    "clave",
    "claves",
    "password",
    "contraseña",
    "permission",
    "permissions",
    "auth",
    "authentication",
    "credential",
    "credentials",
    "secret",
    "secrets",
    "key",
    "keys",
    // User data
    "privacidad",
    "datos",
    "usuario",
    "usuarios",
    "pII",
    "gdpr",
    "privacy",
    "data",
    "user",
    "users",
    "personal",
    // Migrations
    "migración",
    "migracion",
    "migrar",
    "esquema",
    "schema",
    "migration",
    "migrate",
];

/// Signals that a change is mechanical and therefore cheap to resume.
const MECHANICAL_WORDS: &[&str] = &[
    "typo",
    "comentario",
    "comentarios",
    "formato",
    "formateo",
    "lint",
    "fmt",
    "sangría",
    "sangria",
    "espacios",
    "documentación",
    "documentacion",
    "readme",
    "comment",
    "comments",
    "format",
    "formatting",
    "whitespace",
    "indent",
    "docs",
];

// ---------------------------------------------------------------------------
// Classification
// ---------------------------------------------------------------------------

/// Classifies a request into intent and size, recording why.
///
/// This is a heuristic, not a model call. It exists so the protocol can decide
/// deterministically and cheaply, and so the decision is auditable: every
/// reason that fired is reported.
pub fn classify(request: &str) -> Classification {
    let normalized = normalize(request);
    let mut reasons = Vec::new();

    let intent = classify_intent(&normalized, request, &mut reasons);
    let size = classify_size(&normalized, request, &mut reasons);

    Classification {
        intent,
        size,
        reasons,
    }
}

fn classify_intent(normalized: &str, raw: &str, reasons: &mut Vec<String>) -> Intent {
    let asks_question = raw.contains('?') || raw.contains('¿');

    // Review and proposal signals are checked BEFORE imperatives, so a mixed
    // request like "revisa y arregla el módulo" stays read-only.
    //
    // This is a deliberate asymmetry. Treating a review request as authorization
    // can edit files the user wanted only inspected, which is not recoverable
    // from a single word. Treating "añade un plan" as a proposal instead of an
    // implementation is recovered with "sí, hazlo". The cheap mistake wins.
    if let Some(word) = has_any_word(normalized, REVIEW_WORDS) {
        reasons.push(format!("review signal '{word}': read-only"));
        return Intent::Review;
    }
    if let Some(word) = has_any_word(normalized, PROPOSAL_WORDS) {
        reasons.push(format!("proposal signal '{word}': read-only"));
        return Intent::Proposal;
    }

    let implement_hits = count_words(normalized, IMPLEMENT_WORDS);

    // A short acknowledgement authorizes proceeding with an already pending
    // change, but only when it carries no other instruction.
    if let Some(word) = has_any_word(normalized, CONFIRM_WORDS) {
        if word_count(raw) <= 3 && implement_hits == 0 && !asks_question {
            reasons.push(format!("acknowledgement '{word}': authorizes proceeding"));
            return Intent::Implement;
        }
    }

    if implement_hits > 0 {
        // "puedes añadir X?" is a polite imperative, not a question.
        let reason = if asks_question {
            "imperative verb inside a question: polite request, authorizes editing"
        } else {
            "imperative verb: authorizes editing"
        };
        reasons.push(format!("{reason} ({implement_hits} signal(s))"));
        return Intent::Implement;
    }

    if asks_question {
        reasons.push("question mark: read-only".to_string());
        return Intent::Question;
    }

    if let Some(word) = has_any_word(normalized, QUESTION_WORDS) {
        reasons.push(format!("question signal '{word}': read-only"));
        return Intent::Question;
    }

    reasons.push("no authorization signal found".to_string());
    Intent::Ambiguous
}

fn classify_size(normalized: &str, raw: &str, reasons: &mut Vec<String>) -> Size {
    let mut large = false;

    // The diff test: can this be resumed tomorrow from request + git diff?
    if let Some(word) = has_any_word(normalized, MULTI_SESSION_WORDS) {
        reasons.push(format!("size: multi-session signal '{word}'"));
        large = true;
    }
    if let Some(word) = has_any_word(normalized, EXTERNAL_WAIT_WORDS) {
        reasons.push(format!("size: external wait signal '{word}'"));
        large = true;
    }
    if let Some(word) = has_any_word(normalized, HIGH_RISK_WORDS) {
        // ODD raises the process level here even when the diff looks tiny.
        reasons.push(format!("size: high-risk domain '{word}'"));
        large = true;
    }

    // Several distinct deliverables cannot be recovered from a diff alone.
    let deliverables = count_words(normalized, IMPLEMENT_WORDS);
    if deliverables >= 3 {
        reasons.push(format!("size: {deliverables} distinct deliverables"));
        large = true;
    }

    // A long request usually carries context the diff will not preserve.
    let words = word_count(raw);
    if words > 120 {
        reasons.push(format!("size: long request ({words} words)"));
        large = true;
    }

    if large {
        return Size::Large;
    }

    if let Some(word) = has_any_word(normalized, MECHANICAL_WORDS) {
        reasons.push(format!("size: mechanical change '{word}'"));
    } else {
        reasons.push(format!(
            "size: understood, contained risk, resumable from request + diff ({words} words)"
        ));
    }
    Size::Small
}

// ---------------------------------------------------------------------------
// Feature document
// ---------------------------------------------------------------------------

/// One numbered specification, preserving the user's literal wording.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spec {
    /// Stable identifier, e.g. `S1`.
    pub id: String,
    /// The user's text, kept verbatim.
    pub text: String,
}

/// Whether a task is still open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskStatus {
    /// Not done yet.
    Pending,
    /// Done, with the commit that implemented it.
    Done(String),
}

/// One unit of work, linked to the specs it implements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    /// Stable identifier, e.g. `T1`.
    pub id: String,
    /// Spec ids this task implements, e.g. `["S1", "S3"]`.
    pub specs: Vec<String>,
    /// What the task does.
    pub description: String,
    /// Current status.
    pub status: TaskStatus,
}

/// One append-only log entry. `L1` is always the original request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogEntry {
    /// Stable identifier, e.g. `L1`.
    pub id: String,
    /// The text, kept verbatim.
    pub text: String,
}

/// A single ODD feature document.
///
/// This is the whole artifact for large work: not a proposal, a design doc and
/// a task list in separate folders.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatureDoc {
    /// Document title.
    pub title: String,
    /// Numbered specifications.
    pub specs: Vec<Spec>,
    /// Tasks linked to specs.
    pub tasks: Vec<Task>,
    /// Append-only history of the request.
    pub log: Vec<LogEntry>,
}

impl FeatureDoc {
    /// Creates a document from the original request.
    ///
    /// The request becomes both the title source and `L1`, preserved literally.
    /// Nothing is paraphrased: the point is to avoid semantic drift between
    /// what was asked and what gets built.
    pub fn from_request(request: &str) -> Self {
        let title = derive_title(request);
        FeatureDoc {
            title,
            specs: Vec::new(),
            tasks: Vec::new(),
            log: vec![LogEntry {
                id: "L1".to_string(),
                text: request.trim().to_string(),
            }],
        }
    }

    /// Appends a spec and returns its id.
    pub fn add_spec(&mut self, text: &str) -> String {
        let id = format!("S{}", self.specs.len() + 1);
        self.specs.push(Spec {
            id: id.clone(),
            text: text.trim().to_string(),
        });
        id
    }

    /// Appends a task linked to `specs` and returns its id.
    pub fn add_task(&mut self, specs: &[&str], description: &str) -> String {
        let id = format!("T{}", self.tasks.len() + 1);
        self.tasks.push(Task {
            id: id.clone(),
            specs: specs.iter().map(|s| (*s).to_string()).collect(),
            description: description.trim().to_string(),
            status: TaskStatus::Pending,
        });
        id
    }

    /// Appends a log entry and returns its id.
    ///
    /// The log is append-only: `L1` is never rewritten.
    pub fn add_log(&mut self, text: &str) -> String {
        let id = format!("L{}", self.log.len() + 1);
        self.log.push(LogEntry {
            id: id.clone(),
            text: text.trim().to_string(),
        });
        id
    }

    /// Marks a task as done, recording the commit that implemented it.
    pub fn complete_task(&mut self, task_id: &str, commit: &str) -> Result<()> {
        let task = self
            .tasks
            .iter_mut()
            .find(|t| t.id == task_id)
            .with_context(|| format!("no task '{task_id}' in this document"))?;
        task.status = TaskStatus::Done(commit.trim().to_string());
        Ok(())
    }

    /// Number of tasks still pending.
    pub fn pending_tasks(&self) -> usize {
        self.tasks
            .iter()
            .filter(|t| matches!(t.status, TaskStatus::Pending))
            .count()
    }

    /// Renders the document as Markdown.
    pub fn render(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "# {}\n", self.title);

        let _ = writeln!(out, "## Specs");
        if self.specs.is_empty() {
            let _ = writeln!(out, "<!-- sin specs todavía -->");
        }
        for spec in &self.specs {
            let _ = writeln!(out, "- {}: «{}»", spec.id, to_inline(&spec.text));
        }
        let _ = writeln!(out);

        let _ = writeln!(out, "## Tasks");
        if self.tasks.is_empty() {
            let _ = writeln!(out, "<!-- sin tareas todavía -->");
        }
        for task in &self.tasks {
            let status = match &task.status {
                TaskStatus::Pending => "pendiente".to_string(),
                TaskStatus::Done(commit) => format!("commit {commit}"),
            };
            let _ = writeln!(
                out,
                "- {} ({}): {} — {}",
                task.id,
                task.specs.join(", "),
                to_inline(&task.description),
                status
            );
        }
        let _ = writeln!(out);

        let _ = writeln!(out, "## Log");
        for entry in &self.log {
            let _ = writeln!(out, "- {}: «{}»", entry.id, to_inline(&entry.text));
        }

        out
    }

    /// Parses a document rendered by [`FeatureDoc::render`].
    pub fn parse(content: &str) -> Result<Self> {
        let mut title = String::new();
        let mut specs = Vec::new();
        let mut tasks = Vec::new();
        let mut log = Vec::new();

        #[derive(PartialEq)]
        enum Section {
            None,
            Specs,
            Tasks,
            Log,
        }
        let mut section = Section::None;

        for (index, line) in content.lines().enumerate() {
            let line_no = index + 1;
            let trimmed = line.trim();

            if let Some(rest) = trimmed.strip_prefix("# ") {
                if title.is_empty() {
                    title = rest.trim().to_string();
                    continue;
                }
            }
            if trimmed == "## Specs" {
                section = Section::Specs;
                continue;
            }
            if trimmed == "## Tasks" {
                section = Section::Tasks;
                continue;
            }
            if trimmed == "## Log" {
                section = Section::Log;
                continue;
            }

            let Some(item) = trimmed.strip_prefix("- ") else {
                continue;
            };
            let item = item.trim();
            if item.starts_with("<!--") {
                continue;
            }

            match section {
                Section::Specs | Section::Log => {
                    // Format: S1: «text»  /  L1: «text»
                    let (id, text) = item
                        .split_once(':')
                        .with_context(|| format!("line {line_no}: expected 'ID: text'"))?;
                    let id = id.trim().to_string();
                    let text = from_inline(&unquote(text.trim()));

                    if section == Section::Specs {
                        specs.push(Spec { id, text });
                    } else {
                        log.push(LogEntry { id, text });
                    }
                }
                Section::Tasks => {
                    // Format: T1 (S1, S2): description — status
                    //
                    // The spec list lives inside the part before the colon, so
                    // the head must be split separately from the tail.
                    let (head, tail) = item.split_once(':').with_context(|| {
                        format!("line {line_no}: expected 'T1 (S1): description — status'")
                    })?;
                    let (id, specs_raw) = head.split_once('(').with_context(|| {
                        format!("line {line_no}: expected '(' with the spec ids")
                    })?;
                    let specs_raw = specs_raw.trim_end().strip_suffix(')').with_context(|| {
                        format!("line {line_no}: expected ')' after the spec ids")
                    })?;
                    let task_specs: Vec<String> = specs_raw
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();

                    // Split on the LAST em dash so descriptions may contain one.
                    let (description, status_raw) = tail.rsplit_once('—').with_context(|| {
                        format!("line {line_no}: expected 'description — status'")
                    })?;
                    let status_raw = status_raw.trim();
                    let status = if let Some(commit) = status_raw.strip_prefix("commit ") {
                        TaskStatus::Done(commit.trim().to_string())
                    } else {
                        TaskStatus::Pending
                    };

                    tasks.push(Task {
                        id: id.trim().to_string(),
                        specs: task_specs,
                        description: from_inline(description.trim()),
                        status,
                    });
                }
                Section::None => bail!("line {line_no}: item outside any section"),
            }
        }

        if title.is_empty() {
            bail!("document has no '# Title' heading");
        }
        if log.is_empty() {
            bail!("document has no Log entries; L1 must hold the original request");
        }

        Ok(FeatureDoc {
            title,
            specs,
            tasks,
            log,
        })
    }
}

/// Strips the «» or "" quoting used to mark literal user wording.
fn unquote(text: &str) -> String {
    let trimmed = text.trim();
    for (open, close) in [('«', '»'), ('"', '"')] {
        if let Some(inner) = trimmed.strip_prefix(open) {
            if let Some(inner) = inner.strip_suffix(close) {
                return inner.to_string();
            }
        }
    }
    trimmed.to_string()
}

/// Marker standing in for a line break inside a single-line field.
const LINE_BREAK_MARKER: &str = " ⏎ ";

/// Collapses a multi-line value into one line so the document stays parseable.
///
/// The wording itself is preserved: only line breaks become a visible marker,
/// which [`from_inline`] restores. Without this, a multi-line original request
/// in `L1` would break the one-entry-per-line format.
fn to_inline(text: &str) -> String {
    // CRLF first, so a Windows line ending becomes one marker rather than two.
    text.replace("\r\n", LINE_BREAK_MARKER)
        .replace(['\n', '\r'], LINE_BREAK_MARKER)
}

/// Restores the line breaks collapsed by [`to_inline`].
fn from_inline(text: &str) -> String {
    text.replace(LINE_BREAK_MARKER, "\n")
}

/// Builds a short title from a request, without rewriting its meaning.
fn derive_title(request: &str) -> String {
    let first_line = request.lines().next().unwrap_or(request).trim();
    let cleaned = first_line.trim_end_matches(['.', '!', '?', ':']).trim();

    let mut title: String = cleaned.chars().take(72).collect();
    if cleaned.chars().count() > 72 {
        title.push('…');
    }
    if title.is_empty() {
        "Feature sin título".to_string()
    } else {
        title
    }
}

/// Converts a request into a filename-safe slug.
pub fn slugify(text: &str) -> String {
    let mut slug = String::new();
    let mut last_was_dash = true;

    for ch in text.chars() {
        if ch.is_alphanumeric() {
            for lower in ch.to_lowercase() {
                slug.push(lower);
            }
            last_was_dash = false;
        } else if !last_was_dash && !slug.is_empty() {
            slug.push('-');
            last_was_dash = true;
        }
    }

    let slug = slug.trim_matches('-').to_string();
    if slug.is_empty() {
        "feature".to_string()
    } else {
        slug.chars()
            .take(60)
            .collect::<String>()
            .trim_matches('-')
            .to_string()
    }
}

// ---------------------------------------------------------------------------
// Paths
// ---------------------------------------------------------------------------

/// Resolves the directory holding feature documents.
///
/// Defaults to `odd/tasks` under the current working directory, because a
/// feature document is a project artifact, not an app-level one. It is meant to
/// be committed and read by whoever resumes the work.
pub fn tasks_dir() -> Result<PathBuf> {
    if let Some(custom) = std::env::var_os(ODD_DIR_ENV) {
        let path = PathBuf::from(custom);
        if path.is_absolute() {
            return Ok(path);
        }
        return Ok(std::env::current_dir()?.join(path));
    }
    Ok(std::env::current_dir()?.join(ODD_TASKS_DIR))
}

/// Path of a feature document by slug.
pub fn doc_path(slug: &str) -> Result<PathBuf> {
    Ok(tasks_dir()?.join(format!("{slug}.md")))
}

/// Lists every feature document, sorted by name.
pub fn list_docs() -> Result<Vec<(String, FeatureDoc)>> {
    let dir = tasks_dir()?;
    if !dir.exists() {
        return Ok(Vec::new());
    }

    let mut out = Vec::new();
    for entry in
        std::fs::read_dir(&dir).with_context(|| format!("failed to read {}", dir.display()))?
    {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        // A malformed document must not hide the rest of the list.
        let Ok(content) = std::fs::read_to_string(&path) else {
            continue;
        };
        if let Ok(doc) = FeatureDoc::parse(&content) {
            out.push((stem.to_string(), doc));
        }
    }

    out.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(out)
}

/// Loads a feature document by slug.
pub fn load_doc(slug: &str) -> Result<FeatureDoc> {
    let path = doc_path(slug)?;
    let content = std::fs::read_to_string(&path)
        .with_context(|| format!("failed to read {}", path.display()))?;
    FeatureDoc::parse(&content).with_context(|| format!("failed to parse {}", path.display()))
}

/// Writes a feature document, creating the directory if needed.
pub fn save_doc(slug: &str, doc: &FeatureDoc) -> Result<PathBuf> {
    let path = doc_path(slug)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }
    std::fs::write(&path, doc.render())
        .with_context(|| format!("failed to write {}", path.display()))?;
    Ok(path)
}

// ---------------------------------------------------------------------------
// System prompt
// ---------------------------------------------------------------------------

/// ODD rules injected into the system prompt.
///
/// Kept short on purpose: this rides along on every inference, so it must earn
/// its tokens.
pub const ODD_SYSTEM_PROMPT: &str = r#"# Organic-Driven Development (ODD)

Scale process to the real size of the change. Never apply a fixed planning
pipeline to every request.

1. Authorization. A question, a review request or a proposal request is NOT
   authorization to edit. Inspect and answer, then wait. Only an imperative
   ("add", "fix", "refactor") authorizes changing files.

2. Explore in proportion. Read the code related to the change. Do not read half
   the repository to change a literal.

3. Classify by understanding, risk and resumability — never by file count.
   Ask the diff test: if someone opens the original request and `git diff`
   tomorrow, can they continue?

   - Small: understood, contained risk, resumable from request + diff. Do it
     inline. No document, no subagents.
   - Large: multiple sessions, external waits, long requirements, or it touches
     money, permissions, user data or migrations. Write one feature document
     BEFORE editing code, and say how many tasks it holds.

4. One feature document, not an artifact pipeline: `odd/tasks/<feature>.md`
   with `## Specs` (the user's literal wording, numbered S1, S2…), `## Tasks`
   (one line each, with the S# they implement) and `## Log` (L1 is always the
   original request, never rewritten).

5. Preserve the user's exact words for UI labels, error messages, examples and
   acceptance criteria. Do not paraphrase them into abstract requirements.

6. Pass documents by reference. When delegating, give the path to the document
   and the S# references — never a summary. Every paraphrase loses checks.

7. Test first when an executable test exists and the expected result is clear:
   RED, then GREEN, then REFACTOR. One RED test per requested rule, one
   behaviour-preservation test per touched command or option, and nothing
   padded in. If no meaningful test exists, say so and run functional checks.

8. Close with a verified report: what was implemented, what was verified, which
   checks passed, which failed, what remains pending, and the next step."#;

/// Whether ODD system prompt injection is enabled.
///
/// Enabled by default; `HATBOO_ODD=0` (or `false`/`off`/`no`) turns it off.
pub fn is_enabled() -> bool {
    match std::env::var(ODD_ENABLED_ENV) {
        Ok(value) => !matches!(
            value.trim().to_ascii_lowercase().as_str(),
            "0" | "false" | "off" | "no"
        ),
        Err(_) => true,
    }
}

/// System prompt text to inject, or `None` when ODD is disabled.
pub fn system_prompt() -> Option<&'static str> {
    if is_enabled() {
        Some(ODD_SYSTEM_PROMPT)
    } else {
        None
    }
}

/// Absolute path of the active feature document, if any.
///
/// A session may be resumed with a single active feature. This resolves
/// `HATBOO_ODD_FEATURE` to its document path so subagents can be pointed at it
/// by reference instead of by summary.
pub fn active_feature_path() -> Option<PathBuf> {
    let slug = std::env::var("HATBOO_ODD_FEATURE").ok()?;
    let slug = slug.trim();
    if slug.is_empty() {
        return None;
    }
    doc_path(slug).ok().filter(|path| path.is_file())
}

/// Whether `path` looks like an ODD feature document path.
///
/// Requires `odd/tasks/<name>.md` exactly, so a `docs/tasks/` folder from some
/// other tool is not mistaken for an ODD document.
pub fn is_feature_doc(path: &Path) -> bool {
    if path.extension().and_then(|e| e.to_str()) != Some("md") {
        return false;
    }
    let Some(parent) = path.parent() else {
        return false;
    };
    if parent.file_name().and_then(|n| n.to_str()) != Some("tasks") {
        return false;
    }
    parent
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        == Some("odd")
}

#[cfg(test)]
mod tests {
    use super::*;

    // -- normalization and word matching --

    #[test]
    fn normalize_handles_spanish_punctuation() {
        assert_eq!(normalize("¿Puedes añadirlo?"), " puedes añadirlo ");
        assert_eq!(normalize("Añade ODD, por favor."), " añade odd por favor ");
    }

    #[test]
    fn has_word_respects_word_boundaries() {
        let norm = normalize("update the address book");
        assert!(has_word(&norm, "update"));
        assert!(has_word(&norm, "address"));
        assert!(!has_word(&norm, "add"));
    }

    // -- intent classification --

    #[test]
    fn question_is_not_authorization() {
        let c = classify("¿por qué falla este test?");
        assert_eq!(c.intent, Intent::Question);
        assert!(!c.intent.authorizes_edits());
    }

    #[test]
    fn plain_question_without_mark_is_read_only() {
        let c = classify("qué hace la función shorten_path");
        assert_eq!(c.intent, Intent::Question);
        assert!(!c.intent.authorizes_edits());
    }

    #[test]
    fn review_request_is_read_only() {
        let c = classify("revisa todo el módulo de permisos");
        assert_eq!(c.intent, Intent::Review);
        assert!(!c.intent.authorizes_edits());
    }

    #[test]
    fn proposal_request_is_read_only() {
        let c = classify("propón una arquitectura para el clasificador");
        assert_eq!(c.intent, Intent::Proposal);
        assert!(!c.intent.authorizes_edits());
    }

    #[test]
    fn imperative_authorizes_editing() {
        let c = classify("añade un botón de exportar CSV");
        assert_eq!(c.intent, Intent::Implement);
        assert!(c.intent.authorizes_edits());
    }

    #[test]
    fn polite_imperative_still_authorizes() {
        // "puedes añadir X?" is a request to implement, not a question.
        let c = classify("¿puedes añadir ODD al CLI?");
        assert_eq!(c.intent, Intent::Implement);
    }

    #[test]
    fn short_acknowledgement_authorizes_proceeding() {
        let c = classify("dale");
        assert_eq!(c.intent, Intent::Implement);

        let c = classify("sí");
        assert_eq!(c.intent, Intent::Implement);
    }

    #[test]
    fn long_text_containing_si_is_not_an_acknowledgement() {
        let c =
            classify("si el usuario no tiene permisos el flujo debería pedir aprobación manual");
        assert_ne!(c.intent, Intent::Implement);
    }

    #[test]
    fn review_signal_beats_imperative() {
        // "revisa y arregla" stays read-only on purpose: the cheap mistake wins.
        let c = classify("revisa y arregla el módulo de permisos");
        assert_eq!(c.intent, Intent::Review);
        assert!(!c.intent.authorizes_edits());
    }

    #[test]
    fn unclassifiable_request_is_ambiguous() {
        let c = classify("el módulo de sesiones");
        assert_eq!(c.intent, Intent::Ambiguous);
        assert!(!c.intent.authorizes_edits());
    }

    // -- size classification --

    #[test]
    fn mechanical_rename_across_many_files_is_small() {
        // The diff test: file count does not decide size.
        let c = classify("renombra goose_mode a hatboo_mode en los 80 archivos");
        assert_eq!(c.size, Size::Small);
        assert!(!c.needs_feature_doc());
    }

    #[test]
    fn small_risk_change_is_small() {
        let c = classify("arregla el typo en el mensaje de ayuda");
        assert_eq!(c.size, Size::Small);
    }

    #[test]
    fn high_risk_domain_is_large_even_when_short() {
        // One line of invoice rounding is large: the reasoning is not in the diff.
        let c = classify("cambia el redondeo de la factura");
        assert_eq!(c.size, Size::Large);
        assert!(c.needs_feature_doc());
    }

    #[test]
    fn permissions_change_is_large() {
        let c = classify("actualiza el login");
        assert_eq!(c.size, Size::Large);
    }

    #[test]
    fn migration_is_large() {
        let c = classify("crea la migración del esquema");
        assert_eq!(c.size, Size::Large);
    }

    #[test]
    fn multi_session_work_is_large() {
        let c = classify("añade el modo offline, lo retomamos mañana");
        assert_eq!(c.size, Size::Large);
    }

    #[test]
    fn external_wait_is_large() {
        let c = classify("integra el proveedor cuando el otro equipo termine");
        assert_eq!(c.size, Size::Large);
    }

    #[test]
    fn many_deliverables_are_large() {
        let c = classify("añade exportación CSV, crea el endpoint, escribe los tests");
        assert_eq!(c.size, Size::Large);
    }

    #[test]
    fn very_long_request_is_large() {
        let words = vec!["detalle"; 130].join(" ");
        let c = classify(&format!("añade soporte para {words}"));
        assert_eq!(c.size, Size::Large);
    }

    #[test]
    fn classification_reports_its_reasons() {
        let c = classify("cambia el redondeo de la factura");
        assert!(!c.reasons.is_empty());
        assert!(c.reasons.iter().any(|r| r.contains("high-risk")));
    }

    // -- feature document --

    #[test]
    fn from_request_preserves_original_verbatim() {
        let request = "Añade exportar a CSV. Que el botón diga \"Exportar CSV\".";
        let doc = FeatureDoc::from_request(request);
        assert_eq!(doc.log.len(), 1);
        assert_eq!(doc.log[0].id, "L1");
        assert_eq!(doc.log[0].text, request);
    }

    #[test]
    fn ids_increment_independently() {
        let mut doc = FeatureDoc::from_request("haz algo");
        assert_eq!(doc.add_spec("uno"), "S1");
        assert_eq!(doc.add_spec("dos"), "S2");
        assert_eq!(doc.add_task(&["S1"], "tarea uno"), "T1");
        assert_eq!(doc.add_task(&["S1", "S2"], "tarea dos"), "T2");
        assert_eq!(doc.add_log("cambio"), "L2");
    }

    #[test]
    fn render_and_parse_round_trip() {
        let mut doc = FeatureDoc::from_request("Añade exportar a CSV");
        doc.add_spec("El botón dice \"Exportar CSV\"");
        doc.add_spec("Si no hay tareas, el botón aparece deshabilitado");
        doc.add_task(&["S1", "S2"], "botón en la vista de lista");
        doc.add_task(&["S1"], "endpoint GET /tasks/export");
        doc.complete_task("T2", "a1b2c3d").unwrap();

        let rendered = doc.render();
        let parsed = FeatureDoc::parse(&rendered).expect("should parse");

        assert_eq!(parsed, doc);
        assert_eq!(parsed.tasks[1].status, TaskStatus::Done("a1b2c3d".into()));
        assert_eq!(parsed.tasks[0].status, TaskStatus::Pending);
        assert_eq!(parsed.tasks[0].specs, vec!["S1", "S2"]);
        assert_eq!(parsed.pending_tasks(), 1);
    }

    #[test]
    fn empty_document_round_trips() {
        let doc = FeatureDoc::from_request("algo sencillo");
        let parsed = FeatureDoc::parse(&doc.render()).expect("should parse");
        assert_eq!(parsed, doc);
    }

    #[test]
    fn parse_rejects_document_without_log() {
        let content = "# Título\n\n## Specs\n- S1: «algo»\n\n## Tasks\n\n## Log\n";
        assert!(FeatureDoc::parse(content).is_err());
    }

    #[test]
    fn parse_rejects_document_without_title() {
        let content = "## Log\n- L1: «petición»\n";
        assert!(FeatureDoc::parse(content).is_err());
    }

    #[test]
    fn parse_rejects_item_outside_section() {
        let content = "# Título\n\n- S1: «fuera de sitio»\n\n## Log\n- L1: «petición»\n";
        assert!(FeatureDoc::parse(content).is_err());
    }

    #[test]
    fn description_may_contain_em_dash() {
        let mut doc = FeatureDoc::from_request("algo");
        doc.add_task(&["S1"], "migrar datos — paso a paso");
        let parsed = FeatureDoc::parse(&doc.render()).expect("should parse");
        assert_eq!(parsed.tasks[0].description, "migrar datos — paso a paso");
    }

    #[test]
    fn complete_task_rejects_unknown_id() {
        let mut doc = FeatureDoc::from_request("algo");
        assert!(doc.complete_task("T9", "abc").is_err());
    }

    #[test]
    fn log_is_append_only() {
        let mut doc = FeatureDoc::from_request("petición original");
        doc.add_log("cambio: separador ; en vez de ,");
        let parsed = FeatureDoc::parse(&doc.render()).expect("should parse");
        assert_eq!(parsed.log[0].text, "petición original");
        assert_eq!(parsed.log[1].id, "L2");
    }

    // -- slug and title --

    #[test]
    fn slugify_strips_accents_punctuation_and_spaces() {
        assert_eq!(slugify("Añade exportar a CSV"), "añade-exportar-a-csv");
        assert_eq!(slugify("  ¿Qué es esto?!  "), "qué-es-esto");
        assert_eq!(slugify("!!!"), "feature");
    }

    #[test]
    fn slugify_collapses_repeated_separators() {
        assert_eq!(slugify("uno   --  dos"), "uno-dos");
    }

    #[test]
    fn derive_title_uses_first_line_without_trailing_punctuation() {
        assert_eq!(
            derive_title("Añade exportar a CSV.\nMás detalle"),
            "Añade exportar a CSV"
        );
    }

    #[test]
    fn derive_title_truncates_long_requests() {
        let long = "a".repeat(200);
        let title = derive_title(&long);
        assert!(title.ends_with('…'));
        assert!(title.chars().count() <= 73);
    }

    // -- prompt injection --

    #[test]
    fn system_prompt_states_the_authorization_rule() {
        assert!(ODD_SYSTEM_PROMPT.contains("NOT\n   authorization to edit"));
    }

    #[test]
    fn system_prompt_states_file_count_is_not_the_criterion() {
        assert!(ODD_SYSTEM_PROMPT.contains("never by file count"));
    }

    #[test]
    fn system_prompt_states_pass_by_reference() {
        assert!(ODD_SYSTEM_PROMPT.contains("Pass documents by reference"));
    }

    #[test]
    fn is_feature_doc_recognizes_tasks_directory() {
        assert!(is_feature_doc(Path::new("odd/tasks/exportar-csv.md")));
        assert!(!is_feature_doc(Path::new("odd/tasks/exportar-csv.txt")));
        assert!(!is_feature_doc(Path::new("docs/tasks/exportar-csv.md")));
    }
}
