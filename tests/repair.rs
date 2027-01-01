use lau_inheritance::*;

fn chain() -> InheritanceChain {
    let mut c = InheritanceChain::new();
    c.register_maker(old_craftsman());
    c.register_maker(young_apprentice());
    c
}
fn old() -> MakerId {
    MakerId("old-craftsman".into())
}
fn young() -> MakerId {
    MakerId("young-apprentice".into())
}

#[test]
fn lineage_holds_only_ancestors() {
    let mut c = chain();
    let a = c.create_artifact(&old(), ArtifactKind::Tool, "a").unwrap();
    let _other = c.create_artifact(&old(), ArtifactKind::Tool, "b").unwrap();
    let _sibling = c.inherit(&a, &young(), "s").unwrap();
    let child = c.inherit(&a, &young(), "c").unwrap();
    let ids: Vec<_> = c.lineage(&child).iter().map(|x| x.id.clone()).collect();
    assert_eq!(ids, vec![a, child]);
}

#[test]
fn unknown_makers_are_refused_without_a_panic() {
    let mut c = chain();
    let ghost = MakerId("ghost".into());
    assert!(c.create_artifact(&ghost, ArtifactKind::Tool, "x").is_none());
    let a = c.create_artifact(&old(), ArtifactKind::Tool, "a").unwrap();
    assert!(c.inherit(&a, &ghost, "y").is_none());
}

#[test]
fn repeated_calls_do_not_overwrite_or_double_count() {
    let mut c = chain();
    c.create_artifact(&old(), ArtifactKind::Tool, "a").unwrap();
    assert!(!c.register_maker(old_craftsman()));
    assert_eq!(c.makers[&old()].artifacts_created.len(), 1);
    assert!(c.apprentice_to(&young(), &old()));
    assert!(!c.apprentice_to(&young(), &old()));
    assert!(!c.apprentice_to(&old(), &old()));
    assert_eq!(c.makers[&young()].generations, 2);
}
