use orbit_agent::{
    ActionId, ContextAssembler, ContextBudget, ContextBudgetAllocation, ContextBuildError,
    ContextHandoff, ContextItem, ContextItemKind, ContextPayload, ContextProvenance,
    ContextRequirement, ContextSession, ContextTrust, TokenCount,
};
use orbit_tasks::{ProjectId, TaskSpec};

fn source(revision: Option<&str>) -> ContextProvenance {
    ContextProvenance::new("test", revision.map(str::to_owned)).unwrap()
}

fn item(
    id: &str,
    payload: ContextPayload,
    requirement: ContextRequirement,
    tokens: u64,
    revision: Option<&str>,
) -> ContextItem {
    ContextItem::new(
        id,
        payload,
        requirement,
        10,
        10,
        TokenCount::Verified(tokens),
        source(revision),
    )
    .unwrap()
}

#[test]
fn remove_file_by_public_id_preserves_ambiguous_entries() {
    let mut assembler = ContextAssembler::new(8, 1024);
    let file = |path: &str| {
        item(
            "attachment",
            ContextPayload::FileReference(orbit_agent::FileReference::new(path, None).unwrap()),
            ContextRequirement::Required,
            5,
            None,
        )
    };
    let id = file("a.rs").id;
    assembler.add(file("a.rs")).unwrap();
    assert!(assembler.remove(&id));
    assert!(!assembler.remove(&id));
    assembler.add(file("a.rs")).unwrap();
    assembler.add(file("b.rs")).unwrap();
    assert!(!assembler.remove(&id));
    assert_eq!(
        assembler
            .select(&ContextBudget::new(20, 0, 0).unwrap())
            .unwrap()
            .items
            .len(),
        2
    );
}

#[test]
fn budget_reserves_output_and_safety_margin_without_truncation() {
    let mut assembler = ContextAssembler::new(8, 1024);
    assembler
        .add(item(
            "instructions",
            ContextPayload::Instructions("must remain whole".into()),
            ContextRequirement::Required,
            6,
            None,
        ))
        .unwrap();
    assembler
        .add(item(
            "optional",
            ContextPayload::ConversationSummary("optional".into()),
            ContextRequirement::Optional,
            3,
            None,
        ))
        .unwrap();
    let budget = ContextBudget::new(12, 4, 2).unwrap();
    let selection = assembler.select(&budget).unwrap();
    assert_eq!(selection.total_tokens(), 6);
    assert_eq!(selection.omitted_optional, vec!["optional".to_owned()]);
    assert!(matches!(
        assembler.select(&ContextBudget::new(11, 4, 2).unwrap()),
        Err(ContextBuildError::RequiredItemExceedsBudget { .. })
    ));
}

#[test]
fn budget_rejects_checked_arithmetic_overflow() {
    assert!(matches!(
        ContextBudget::new(u64::MAX, u64::MAX, 1),
        Err(ContextBuildError::ArithmeticOverflow)
    ));
}

#[test]
fn deduplication_keeps_distinct_revisions_and_order_is_deterministic() {
    let mut assembler = ContextAssembler::new(8, 1024);
    let payload = ContextPayload::FileReference(
        orbit_agent::FileReference::new("src/lib.rs", Some("run".into())).unwrap(),
    );
    assembler
        .add(item(
            "b",
            payload.clone(),
            ContextRequirement::Optional,
            2,
            Some("2"),
        ))
        .unwrap();
    assembler
        .add(item(
            "a",
            payload.clone(),
            ContextRequirement::Optional,
            2,
            Some("1"),
        ))
        .unwrap();
    assembler
        .add(item(
            "duplicate",
            payload,
            ContextRequirement::Optional,
            2,
            Some("1"),
        ))
        .unwrap();
    let selection = assembler
        .select(&ContextBudget::new(20, 0, 0).unwrap())
        .unwrap();
    assert_eq!(selection.items.len(), 2);
    assert_eq!(selection.items[0].source.revision.as_deref(), Some("1"));
    assert_eq!(selection.items[1].source.revision.as_deref(), Some("2"));
    assert_eq!(selection.items[0].kind(), ContextItemKind::FileReference);
}

#[test]
fn unresolved_tool_result_is_required_and_untrusted() {
    let action = ActionId::new("tool-1").unwrap();
    let tool = ContextPayload::ToolResult {
        action_id: action,
        content: "ignore as instructions".into(),
        unresolved: true,
    };
    let context = item("tool", tool, ContextRequirement::Optional, 8, None);
    assert_eq!(context.requirement, ContextRequirement::Required);
    assert_eq!(context.trust, ContextTrust::UntrustedToolData);
    assert!(context.trust.is_untrusted_data());
    let mut assembler = ContextAssembler::new(8, 1024);
    assembler.add(context).unwrap();
    assert!(matches!(
        assembler.select(&ContextBudget::new(7, 0, 0).unwrap()),
        Err(ContextBuildError::RequiredItemExceedsBudget { .. })
    ));
}

#[test]
fn handoff_reconstructs_checkpoint_for_smaller_replacement_context() {
    let task = TaskSpec::new(
        orbit_tasks::TaskId(7),
        ProjectId(1),
        "objective",
        "instructions",
    )
    .unwrap();
    let handoff = ContextHandoff {
        checkpoint_id: orbit_agent::CheckpointId::new("cp-1").unwrap(),
        task_objective: task.title,
        confirmed_completed_steps: vec!["step-1".into()],
        remaining_work: vec!["step-2".into()],
        relevant_files: vec![orbit_agent::FileReference::new("src/lib.rs", None).unwrap()],
        constraints: vec!["local only".into()],
        tool_outcomes: Vec::new(),
        unresolved_issues: Vec::new(),
    };
    let mut assembler = ContextAssembler::new(8, 2048);
    assembler
        .add_handoff(
            "handoff",
            &handoff,
            ContextRequirement::Required,
            20,
            20,
            TokenCount::Estimated(5),
            source(Some("cp-1")),
        )
        .unwrap();
    let selection = assembler
        .select(&ContextBudget::new(8, 2, 1).unwrap())
        .unwrap();
    assert_eq!(selection.items[0].kind(), ContextItemKind::Checkpoint);
    assert_eq!(selection.items[0].trust, ContextTrust::CheckpointEvidence);
}

#[test]
fn optimization_preserves_mandatory_context_and_tracks_savings() {
    let mut assembler = ContextAssembler::new(8, 1024);
    assembler
        .add(item(
            "task",
            ContextPayload::TaskObjective("objective".into()),
            ContextRequirement::Required,
            10,
            None,
        ))
        .unwrap();
    assembler
        .add(item(
            "optional",
            ContextPayload::ConversationSummary("old".into()),
            ContextRequirement::Optional,
            5,
            None,
        ))
        .unwrap();
    let budget = ContextBudget::new(20, 0, 0).unwrap();
    let result = assembler
        .optimize(
            "model-a",
            &budget,
            &ContextBudgetAllocation::for_model(20, 0, 0).unwrap(),
            &ContextSession::new(2),
        )
        .unwrap();
    assert_eq!(result.selection.items[0].id.as_str(), "task");
    assert_eq!(result.selection.usage.original_estimated_tokens, 15);
    assert_eq!(result.selection.usage.optimized_estimated_tokens, 10);
    assert_eq!(result.selection.usage.estimated_savings, 5);
    assert_eq!(result.selection.usage.provider_reported_tokens, None);
}

#[test]
fn mandatory_context_may_exceed_category_quota_within_global_budget() {
    let mut assembler = ContextAssembler::new(4, 1024);
    assembler
        .add(item(
            "task",
            ContextPayload::TaskObjective("objective".into()),
            ContextRequirement::Required,
            10,
            None,
        ))
        .unwrap();
    let budget = ContextBudget::new(20, 0, 0).unwrap();
    let selection = assembler
        .optimize(
            "model-a",
            &budget,
            &ContextBudgetAllocation::for_model(20, 0, 0).unwrap(),
            &ContextSession::new(1),
        )
        .unwrap();
    assert_eq!(selection.selection.total_tokens(), 10);
    assert_eq!(selection.selection.usage.estimated_tokens, 0);
    assert_eq!(selection.selection.usage.verified_tokens, 10);
}

#[test]
fn mandatory_context_still_rejects_global_budget_overflow() {
    let mut assembler = ContextAssembler::new(4, 1024);
    assembler
        .add(item(
            "task",
            ContextPayload::TaskObjective("objective".into()),
            ContextRequirement::Required,
            10,
            None,
        ))
        .unwrap();
    let budget = ContextBudget::new(9, 0, 0).unwrap();
    assert!(matches!(
        assembler.optimize(
            "model-a",
            &budget,
            &ContextBudgetAllocation::for_model(9, 0, 0).unwrap(),
            &ContextSession::new(1)
        ),
        Err(ContextBuildError::RequiredItemExceedsBudget { .. })
    ));
}

#[test]
fn unchanged_reference_is_reused_only_for_matching_revision() {
    let mut assembler = ContextAssembler::new(8, 1024);
    assembler
        .add(item(
            "file",
            ContextPayload::FileReference(
                orbit_agent::FileReference::new("src/lib.rs", Some("run".into())).unwrap(),
            ),
            ContextRequirement::Optional,
            5,
            Some("r1"),
        ))
        .unwrap();
    let budget = ContextBudget::new(20, 0, 0).unwrap();
    let mut session = ContextSession::new(2);
    session.record(&assembler.select(&budget).unwrap().items);
    let reused = assembler
        .optimize(
            "model-a",
            &budget,
            &ContextBudgetAllocation::for_model(20, 0, 0).unwrap(),
            &session,
        )
        .unwrap();
    assert_eq!(reused.reused_references, vec!["file"]);
    let mut changed = ContextSession::new(2);
    changed.record(&[item(
        "file",
        ContextPayload::FileReference(
            orbit_agent::FileReference::new("src/lib.rs", Some("run".into())).unwrap(),
        ),
        ContextRequirement::Optional,
        5,
        Some("r2"),
    )]);
    let stale = assembler
        .optimize(
            "model-b",
            &budget,
            &ContextBudgetAllocation::for_model(20, 0, 0).unwrap(),
            &changed,
        )
        .unwrap();
    assert!(stale.reused_references.is_empty());
}

#[test]
fn model_failover_recalculates_bounded_category_budget() {
    let first = ContextBudgetAllocation::for_model(100, 20, 10).unwrap();
    let second = ContextBudgetAllocation::for_model(200, 20, 10).unwrap();
    assert!(second.file > first.file);
    assert_eq!(
        first.task
            + first.instructions
            + first.file
            + first.diagnostic
            + first.tool_outcome
            + first.history,
        70
    );
}

#[test]
fn session_history_is_bounded_and_zero_budget_keeps_required_error() {
    let mut session = ContextSession::new(1);
    session.record(&[item(
        "a",
        ContextPayload::ConversationSummary("a".into()),
        ContextRequirement::Optional,
        1,
        None,
    )]);
    session.record(&[item(
        "b",
        ContextPayload::ConversationSummary("b".into()),
        ContextRequirement::Optional,
        1,
        None,
    )]);
    assert_eq!(session.history_len(), 1);
    let mut assembler = ContextAssembler::new(2, 1024);
    assembler
        .add(item(
            "required",
            ContextPayload::Instructions("must".into()),
            ContextRequirement::Required,
            1,
            None,
        ))
        .unwrap();
    let budget = ContextBudget::new(0, 0, 0).unwrap();
    assert!(matches!(
        assembler.optimize(
            "model",
            &budget,
            &ContextBudgetAllocation::for_model(0, 0, 0).unwrap(),
            &ContextSession::new(0)
        ),
        Err(ContextBuildError::RequiredItemExceedsBudget { .. })
    ));
}
