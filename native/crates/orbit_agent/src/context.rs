use crate::checkpoint::{ActionId, CheckpointError, FileReference};
use crate::journal::JournalStatus;
use crate::recovery::{ContextHandoff, ToolOutcomeSummary};
use std::cmp::Ordering;
use std::collections::{BTreeMap, VecDeque};
use std::fmt;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum TokenCount {
    Estimated(u64),
    Verified(u64),
}

impl TokenCount {
    pub const fn value(self) -> u64 {
        match self {
            Self::Estimated(value) | Self::Verified(value) => value,
        }
    }

    fn prefer(self, other: Self) -> Self {
        match (self, other) {
            (Self::Verified(left), Self::Verified(right)) => Self::Verified(left.max(right)),
            (Self::Verified(value), Self::Estimated(_))
            | (Self::Estimated(_), Self::Verified(value)) => Self::Verified(value),
            (Self::Estimated(left), Self::Estimated(right)) => Self::Estimated(left.max(right)),
        }
    }
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ContextItemId(String);

impl ContextItemId {
    pub fn new(value: impl Into<String>) -> Result<Self, ContextBuildError> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(ContextBuildError::EmptyIdentity("context item"));
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ContextProvenance {
    pub source: String,
    pub revision: Option<String>,
}

impl ContextProvenance {
    pub fn new(
        source: impl Into<String>,
        revision: Option<String>,
    ) -> Result<Self, ContextBuildError> {
        let source = source.into();
        if source.trim().is_empty() {
            return Err(ContextBuildError::EmptyIdentity("context source"));
        }
        Ok(Self { source, revision })
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ContextRequirement {
    Required,
    Optional,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ContextTrust {
    TaskInstruction,
    UntrustedSkillData,
    CheckpointEvidence,
    ConversationSummary,
    UntrustedDiagnosticData,
    UntrustedFileData,
    UntrustedToolData,
}

impl ContextTrust {
    pub const fn is_untrusted_data(self) -> bool {
        matches!(
            self,
            Self::UntrustedSkillData
                | Self::UntrustedDiagnosticData
                | Self::UntrustedFileData
                | Self::UntrustedToolData
        )
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ContextItemKind {
    TaskObjective,
    Instructions,
    FileReference,
    Diagnostic,
    ToolResult,
    ConversationSummary,
    Checkpoint,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ContextCategory {
    Task,
    Instructions,
    File,
    Diagnostic,
    ToolOutcome,
    History,
}

impl ContextItemKind {
    pub const fn category(self) -> ContextCategory {
        match self {
            Self::TaskObjective => ContextCategory::Task,
            Self::Instructions => ContextCategory::Instructions,
            Self::FileReference => ContextCategory::File,
            Self::Diagnostic => ContextCategory::Diagnostic,
            Self::ToolResult => ContextCategory::ToolOutcome,
            Self::ConversationSummary | Self::Checkpoint => ContextCategory::History,
        }
    }
}

impl ContextItemKind {
    const fn order(self) -> u8 {
        match self {
            Self::TaskObjective => 0,
            Self::Instructions => 1,
            Self::Checkpoint => 2,
            Self::ToolResult => 3,
            Self::Diagnostic => 4,
            Self::FileReference => 5,
            Self::ConversationSummary => 6,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ContextPayload {
    TaskObjective(String),
    Instructions(String),
    SkillInstructions(String),
    FileReference(FileReference),
    Diagnostic {
        file: Option<FileReference>,
        message: String,
    },
    ToolResult {
        action_id: ActionId,
        content: String,
        unresolved: bool,
    },
    ConversationSummary(String),
    Checkpoint(ContextHandoff),
}

impl ContextPayload {
    pub const fn kind(&self) -> ContextItemKind {
        match self {
            Self::TaskObjective(_) => ContextItemKind::TaskObjective,
            Self::Instructions(_) | Self::SkillInstructions(_) => ContextItemKind::Instructions,
            Self::FileReference(_) => ContextItemKind::FileReference,
            Self::Diagnostic { .. } => ContextItemKind::Diagnostic,
            Self::ToolResult { .. } => ContextItemKind::ToolResult,
            Self::ConversationSummary(_) => ContextItemKind::ConversationSummary,
            Self::Checkpoint(_) => ContextItemKind::Checkpoint,
        }
    }

    const fn trust(&self) -> ContextTrust {
        match self {
            Self::TaskObjective(_) | Self::Instructions(_) => ContextTrust::TaskInstruction,
            Self::SkillInstructions(_) => ContextTrust::UntrustedSkillData,
            Self::FileReference(_) => ContextTrust::UntrustedFileData,
            Self::Diagnostic { .. } => ContextTrust::UntrustedDiagnosticData,
            Self::ToolResult { .. } => ContextTrust::UntrustedToolData,
            Self::ConversationSummary(_) => ContextTrust::ConversationSummary,
            Self::Checkpoint(_) => ContextTrust::CheckpointEvidence,
        }
    }

    fn forces_required(&self) -> bool {
        match self {
            Self::TaskObjective(_) | Self::Instructions(_) => true,
            Self::ToolResult { unresolved, .. } => *unresolved,
            Self::Checkpoint(handoff) => handoff
                .tool_outcomes
                .iter()
                .any(|outcome| outcome.status == JournalStatus::OutcomeUnknown),
            _ => false,
        }
    }

    fn payload_bytes(&self) -> Result<usize, ContextBuildError> {
        let mut total = 0usize;
        match self {
            Self::TaskObjective(value)
            | Self::Instructions(value)
            | Self::SkillInstructions(value)
            | Self::ConversationSummary(value) => add_bytes(&mut total, value.len())?,
            Self::FileReference(reference) => add_file_bytes(&mut total, reference)?,
            Self::Diagnostic { file, message } => {
                if let Some(file) = file {
                    add_file_bytes(&mut total, file)?;
                }
                add_bytes(&mut total, message.len())?;
            }
            Self::ToolResult {
                action_id, content, ..
            } => {
                add_bytes(&mut total, action_id.as_str().len())?;
                add_bytes(&mut total, content.len())?;
            }
            Self::Checkpoint(handoff) => add_handoff_bytes(&mut total, handoff)?,
        }
        Ok(total)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContextItem {
    pub id: ContextItemId,
    pub payload: ContextPayload,
    pub requirement: ContextRequirement,
    pub priority: u32,
    pub relevance: u32,
    pub tokens: TokenCount,
    pub source: ContextProvenance,
    pub trust: ContextTrust,
}

impl ContextItem {
    pub fn new(
        id: impl Into<String>,
        payload: ContextPayload,
        requirement: ContextRequirement,
        priority: u32,
        relevance: u32,
        tokens: TokenCount,
        source: ContextProvenance,
    ) -> Result<Self, ContextBuildError> {
        let id = ContextItemId::new(id)?;
        let requirement = if payload.forces_required() {
            ContextRequirement::Required
        } else {
            requirement
        };
        let trust = payload.trust();
        Ok(Self {
            id,
            payload,
            requirement,
            priority,
            relevance,
            tokens,
            source,
            trust,
        })
    }

    pub fn from_handoff(
        id: impl Into<String>,
        handoff: &ContextHandoff,
        requirement: ContextRequirement,
        priority: u32,
        relevance: u32,
        tokens: TokenCount,
        source: ContextProvenance,
    ) -> Result<Self, ContextBuildError> {
        Self::new(
            id,
            ContextPayload::Checkpoint(handoff.clone()),
            requirement,
            priority,
            relevance,
            tokens,
            source,
        )
    }

    pub const fn kind(&self) -> ContextItemKind {
        self.payload.kind()
    }

    pub fn payload_bytes(&self) -> Result<usize, ContextBuildError> {
        self.payload.payload_bytes()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContextBudget {
    pub context_window: u64,
    pub reserved_output: u64,
    pub safety_margin: u64,
    available_tokens: u64,
}

impl ContextBudget {
    pub fn new(
        context_window: u64,
        reserved_output: u64,
        safety_margin: u64,
    ) -> Result<Self, ContextBuildError> {
        let reserved = reserved_output
            .checked_add(safety_margin)
            .ok_or(ContextBuildError::ArithmeticOverflow)?;
        let available_tokens =
            context_window
                .checked_sub(reserved)
                .ok_or(ContextBuildError::InvalidBudget {
                    context_window,
                    reserved_output,
                    safety_margin,
                })?;
        Ok(Self {
            context_window,
            reserved_output,
            safety_margin,
            available_tokens,
        })
    }

    pub const fn available_tokens(&self) -> u64 {
        self.available_tokens
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContextTokenUsage {
    pub estimated_tokens: u64,
    pub verified_tokens: u64,
    pub original_estimated_tokens: u64,
    pub optimized_estimated_tokens: u64,
    pub estimated_savings: u64,
    pub provider_reported_tokens: Option<u64>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContextSelection {
    pub items: Vec<ContextItem>,
    pub omitted_optional: Vec<String>,
    pub available_tokens: u64,
    pub total_tokens: u64,
    pub usage: ContextTokenUsage,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContextBudgetAllocation {
    pub task: u64,
    pub instructions: u64,
    pub file: u64,
    pub diagnostic: u64,
    pub tool_outcome: u64,
    pub history: u64,
}

impl ContextBudgetAllocation {
    pub fn for_model(
        context_window: u64,
        reserved_output: u64,
        safety_margin: u64,
    ) -> Result<Self, ContextBuildError> {
        let budget = ContextBudget::new(context_window, reserved_output, safety_margin)?;
        let available = budget.available_tokens();
        let shares = [30u64, 15, 25, 10, 10, 10];
        let mut values = [0u64; 6];
        let mut total = 0u64;
        for (index, share) in shares.iter().enumerate() {
            values[index] = available
                .checked_mul(*share)
                .ok_or(ContextBuildError::ArithmeticOverflow)?
                / 100;
            total = total
                .checked_add(values[index])
                .ok_or(ContextBuildError::ArithmeticOverflow)?;
        }
        values[0] = values[0]
            .checked_add(
                available
                    .checked_sub(total)
                    .ok_or(ContextBuildError::ArithmeticOverflow)?,
            )
            .ok_or(ContextBuildError::ArithmeticOverflow)?;
        Ok(Self {
            task: values[0],
            instructions: values[1],
            file: values[2],
            diagnostic: values[3],
            tool_outcome: values[4],
            history: values[5],
        })
    }

    pub const fn for_category(&self, category: ContextCategory) -> u64 {
        match category {
            ContextCategory::Task => self.task,
            ContextCategory::Instructions => self.instructions,
            ContextCategory::File => self.file,
            ContextCategory::Diagnostic => self.diagnostic,
            ContextCategory::ToolOutcome => self.tool_outcome,
            ContextCategory::History => self.history,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContextSession {
    max_history: usize,
    revisions: BTreeMap<String, String>,
    updates: VecDeque<Vec<String>>,
}

impl ContextSession {
    pub fn new(max_history: usize) -> Self {
        Self {
            max_history,
            revisions: BTreeMap::new(),
            updates: VecDeque::new(),
        }
    }

    pub fn record(&mut self, items: &[ContextItem]) {
        let mut update = Vec::new();
        for item in items {
            if let (ContextPayload::FileReference(file), Some(revision)) =
                (&item.payload, &item.source.revision)
            {
                self.revisions.insert(file.path.clone(), revision.clone());
                while self.revisions.len() > self.max_history {
                    let Some(key) = self.revisions.keys().next().cloned() else {
                        break;
                    };
                    self.revisions.remove(&key);
                }
            }
            update.push(item.id.as_str().to_owned());
        }
        if self.max_history == 0 {
            return;
        }
        self.updates.push_back(update);
        while self.updates.len() > self.max_history {
            self.updates.pop_front();
        }
    }

    pub fn can_resolve_unchanged(&self, item: &ContextItem) -> bool {
        match (&item.payload, &item.source.revision) {
            (ContextPayload::FileReference(file), Some(revision)) => {
                self.revisions.get(&file.path) == Some(revision)
            }
            _ => false,
        }
    }

    pub fn history_len(&self) -> usize {
        self.updates.len()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OptimizedContext {
    pub selection: ContextSelection,
    pub reused_references: Vec<String>,
    pub model: String,
}

impl ContextSelection {
    pub const fn total_tokens(&self) -> u64 {
        self.total_tokens
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ContextBuildError {
    EmptyIdentity(&'static str),
    InvalidBudget {
        context_window: u64,
        reserved_output: u64,
        safety_margin: u64,
    },
    ArithmeticOverflow,
    TooManyItems {
        max_items: usize,
    },
    ItemTooLarge {
        id: String,
        bytes: usize,
        max_bytes: usize,
    },
    RequiredItemExceedsBudget {
        id: String,
        required_tokens: u64,
        available_tokens: u64,
    },
    InvalidCheckpoint(CheckpointError),
}

impl fmt::Display for ContextBuildError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyIdentity(name) => write!(formatter, "empty identity: {name}"),
            Self::InvalidBudget { .. } => formatter.write_str("invalid context budget"),
            Self::ArithmeticOverflow => formatter.write_str("context arithmetic overflow"),
            Self::TooManyItems { max_items } => {
                write!(formatter, "context item limit exceeded: {max_items}")
            }
            Self::ItemTooLarge {
                id,
                bytes,
                max_bytes,
            } => {
                write!(
                    formatter,
                    "context item {id} is {bytes} bytes, limit {max_bytes}"
                )
            }
            Self::RequiredItemExceedsBudget { id, .. } => {
                write!(formatter, "required context item exceeds budget: {id}")
            }
            Self::InvalidCheckpoint(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for ContextBuildError {}

pub struct ContextAssembler {
    max_items: usize,
    max_item_payload_bytes: usize,
    items: BTreeMap<String, ContextItem>,
}

impl ContextAssembler {
    pub fn new(max_items: usize, max_item_payload_bytes: usize) -> Self {
        Self {
            max_items,
            max_item_payload_bytes,
            items: BTreeMap::new(),
        }
    }

    pub fn add(&mut self, item: ContextItem) -> Result<(), ContextBuildError> {
        let bytes = item.payload_bytes()?;
        if bytes > self.max_item_payload_bytes {
            return Err(ContextBuildError::ItemTooLarge {
                id: item.id.as_str().to_owned(),
                bytes,
                max_bytes: self.max_item_payload_bytes,
            });
        }
        let key = dedupe_key(&item);
        if let Some(existing) = self.items.get_mut(&key) {
            *existing = merge_items(existing.clone(), item);
            return Ok(());
        }
        if self.items.len() >= self.max_items {
            return Err(ContextBuildError::TooManyItems {
                max_items: self.max_items,
            });
        }
        self.items.insert(key, item);
        Ok(())
    }

    pub(crate) fn file_references(&self) -> Vec<(ContextItemId, String)> {
        self.items
            .values()
            .filter_map(|item| match &item.payload {
                ContextPayload::FileReference(file) => Some((item.id.clone(), file.path.clone())),
                _ => None,
            })
            .collect()
    }

    pub fn remove(&mut self, id: &ContextItemId) -> bool {
        let mut matches = self.items.iter().filter(|(_, item)| &item.id == id);
        let Some((key, _)) = matches.next() else {
            return false;
        };
        if matches.next().is_some() {
            return false;
        }
        self.items.remove(&key.clone()).is_some()
    }

    pub fn add_handoff(
        &mut self,
        id: impl Into<String>,
        handoff: &ContextHandoff,
        requirement: ContextRequirement,
        priority: u32,
        relevance: u32,
        tokens: TokenCount,
        source: ContextProvenance,
    ) -> Result<(), ContextBuildError> {
        self.add(ContextItem::from_handoff(
            id,
            handoff,
            requirement,
            priority,
            relevance,
            tokens,
            source,
        )?)
    }

    pub fn select(&self, budget: &ContextBudget) -> Result<ContextSelection, ContextBuildError> {
        let mut items: Vec<&ContextItem> = self.items.values().collect();
        items.sort_by(|left, right| compare_items(left, right));
        let mut remaining = budget.available_tokens;
        let mut selected = Vec::new();
        let mut omitted_optional = Vec::new();
        let mut estimated_tokens = 0u64;
        let mut verified_tokens = 0u64;
        let mut total_tokens = 0u64;
        for item in items {
            let tokens = item.tokens.value();
            if item.requirement == ContextRequirement::Required && tokens > remaining {
                return Err(ContextBuildError::RequiredItemExceedsBudget {
                    id: item.id.as_str().to_owned(),
                    required_tokens: tokens,
                    available_tokens: remaining,
                });
            }
            if tokens > remaining {
                omitted_optional.push(item.id.as_str().to_owned());
                continue;
            }
            total_tokens = total_tokens
                .checked_add(tokens)
                .ok_or(ContextBuildError::ArithmeticOverflow)?;
            remaining = remaining
                .checked_sub(tokens)
                .ok_or(ContextBuildError::ArithmeticOverflow)?;
            match item.tokens {
                TokenCount::Estimated(value) => {
                    estimated_tokens = estimated_tokens
                        .checked_add(value)
                        .ok_or(ContextBuildError::ArithmeticOverflow)?;
                }
                TokenCount::Verified(value) => {
                    verified_tokens = verified_tokens
                        .checked_add(value)
                        .ok_or(ContextBuildError::ArithmeticOverflow)?;
                }
            }
            selected.push(item.clone());
        }
        Ok(ContextSelection {
            items: selected,
            omitted_optional,
            available_tokens: budget.available_tokens,
            total_tokens,
            usage: ContextTokenUsage {
                estimated_tokens,
                verified_tokens,
                original_estimated_tokens: estimated_tokens,
                optimized_estimated_tokens: estimated_tokens,
                estimated_savings: 0,
                provider_reported_tokens: None,
            },
        })
    }

    pub fn optimize(
        &self,
        model: impl Into<String>,
        budget: &ContextBudget,
        allocation: &ContextBudgetAllocation,
        session: &ContextSession,
    ) -> Result<OptimizedContext, ContextBuildError> {
        let mut items: Vec<&ContextItem> = self.items.values().collect();
        items.sort_by(|left, right| compare_items(left, right));
        let original_estimated_tokens = items.iter().try_fold(0u64, |total, item| {
            total
                .checked_add(match item.tokens {
                    TokenCount::Estimated(value) => value,
                    TokenCount::Verified(value) => value,
                })
                .ok_or(ContextBuildError::ArithmeticOverflow)
        })?;
        let mut remaining = budget.available_tokens;
        let mut category_remaining = BTreeMap::new();
        for category in [
            ContextCategory::Task,
            ContextCategory::Instructions,
            ContextCategory::File,
            ContextCategory::Diagnostic,
            ContextCategory::ToolOutcome,
            ContextCategory::History,
        ] {
            category_remaining.insert(category, allocation.for_category(category));
        }
        let mut selected = Vec::new();
        let mut reused_references = Vec::new();
        let mut omitted_optional = Vec::new();
        for item in items {
            if session.can_resolve_unchanged(item)
                && item.requirement == ContextRequirement::Optional
            {
                reused_references.push(item.id.as_str().to_owned());
                continue;
            }
            let tokens = item.tokens.value();
            let category = item.kind().category();
            let quota = category_remaining.get(&category).copied().unwrap_or(0);
            if tokens > remaining
                || (item.requirement == ContextRequirement::Optional && tokens > quota)
            {
                if item.requirement == ContextRequirement::Required {
                    return Err(ContextBuildError::RequiredItemExceedsBudget {
                        id: item.id.as_str().to_owned(),
                        required_tokens: tokens,
                        available_tokens: remaining,
                    });
                }
                omitted_optional.push(item.id.as_str().to_owned());
                continue;
            }
            remaining = remaining
                .checked_sub(tokens)
                .ok_or(ContextBuildError::ArithmeticOverflow)?;
            let remaining_category =
                if item.requirement == ContextRequirement::Required && tokens > quota {
                    0
                } else {
                    quota
                        .checked_sub(tokens)
                        .ok_or(ContextBuildError::ArithmeticOverflow)?
                };
            category_remaining.insert(category, remaining_category);
            selected.push(item.clone());
        }
        let optimized_estimated_tokens = selected.iter().try_fold(0u64, |total, item| {
            total
                .checked_add(item.tokens.value())
                .ok_or(ContextBuildError::ArithmeticOverflow)
        })?;
        let estimated_savings = original_estimated_tokens
            .checked_sub(optimized_estimated_tokens)
            .ok_or(ContextBuildError::ArithmeticOverflow)?;
        let mut selection = self.select(budget)?;
        selection.items = selected;
        selection.omitted_optional = omitted_optional;
        selection.total_tokens = optimized_estimated_tokens;
        selection.usage.estimated_tokens = selection
            .items
            .iter()
            .filter_map(|item| match item.tokens {
                TokenCount::Estimated(value) => Some(value),
                TokenCount::Verified(_) => None,
            })
            .try_fold(0u64, |total, value| {
                total
                    .checked_add(value)
                    .ok_or(ContextBuildError::ArithmeticOverflow)
            })?;
        selection.usage.verified_tokens = selection
            .items
            .iter()
            .filter_map(|item| match item.tokens {
                TokenCount::Estimated(_) => None,
                TokenCount::Verified(value) => Some(value),
            })
            .try_fold(0u64, |total, value| {
                total
                    .checked_add(value)
                    .ok_or(ContextBuildError::ArithmeticOverflow)
            })?;
        selection.usage.original_estimated_tokens = original_estimated_tokens;
        selection.usage.optimized_estimated_tokens = optimized_estimated_tokens;
        selection.usage.estimated_savings = estimated_savings;
        Ok(OptimizedContext {
            selection,
            reused_references,
            model: model.into(),
        })
    }
}

fn dedupe_key(item: &ContextItem) -> String {
    format!(
        "{:?}|{}|{}|{:?}",
        item.kind(),
        item.source.source,
        item.source.revision.as_deref().unwrap_or_default(),
        item.payload
    )
}

fn merge_items(left: ContextItem, right: ContextItem) -> ContextItem {
    let requirement = if left.requirement == ContextRequirement::Required
        || right.requirement == ContextRequirement::Required
    {
        ContextRequirement::Required
    } else {
        ContextRequirement::Optional
    };
    let preferred_id = if left.id <= right.id {
        left.id
    } else {
        right.id
    };
    ContextItem {
        id: preferred_id,
        payload: left.payload,
        requirement,
        priority: left.priority.max(right.priority),
        relevance: left.relevance.max(right.relevance),
        tokens: left.tokens.prefer(right.tokens),
        source: left.source,
        trust: left.trust,
    }
}

fn compare_items(left: &ContextItem, right: &ContextItem) -> Ordering {
    requirement_order(left.requirement)
        .cmp(&requirement_order(right.requirement))
        .then_with(|| right.priority.cmp(&left.priority))
        .then_with(|| right.relevance.cmp(&left.relevance))
        .then_with(|| left.kind().order().cmp(&right.kind().order()))
        .then_with(|| left.source.source.cmp(&right.source.source))
        .then_with(|| left.source.revision.cmp(&right.source.revision))
        .then_with(|| left.id.cmp(&right.id))
}

const fn requirement_order(requirement: ContextRequirement) -> u8 {
    match requirement {
        ContextRequirement::Required => 0,
        ContextRequirement::Optional => 1,
    }
}

fn add_bytes(total: &mut usize, bytes: usize) -> Result<(), ContextBuildError> {
    *total = total
        .checked_add(bytes)
        .ok_or(ContextBuildError::ArithmeticOverflow)?;
    Ok(())
}

fn add_file_bytes(total: &mut usize, file: &FileReference) -> Result<(), ContextBuildError> {
    add_bytes(total, file.path.len())?;
    if let Some(symbol) = &file.symbol {
        add_bytes(total, symbol.len())?;
    }
    Ok(())
}

fn add_handoff_bytes(total: &mut usize, handoff: &ContextHandoff) -> Result<(), ContextBuildError> {
    add_bytes(total, handoff.checkpoint_id.as_str().len())?;
    add_bytes(total, handoff.task_objective.len())?;
    for value in handoff
        .confirmed_completed_steps
        .iter()
        .chain(handoff.remaining_work.iter())
        .chain(handoff.constraints.iter())
        .chain(handoff.unresolved_issues.iter())
    {
        add_bytes(total, value.len())?;
    }
    for file in &handoff.relevant_files {
        add_file_bytes(total, file)?;
    }
    for outcome in &handoff.tool_outcomes {
        add_tool_outcome_bytes(total, outcome)?;
    }
    Ok(())
}

fn add_tool_outcome_bytes(
    total: &mut usize,
    outcome: &ToolOutcomeSummary,
) -> Result<(), ContextBuildError> {
    add_bytes(total, outcome.action_id.as_str().len())?;
    add_bytes(total, std::mem::size_of_val(&outcome.status))?;
    add_bytes(total, std::mem::size_of_val(&outcome.effect))?;
    Ok(())
}
