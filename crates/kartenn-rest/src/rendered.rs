//! What each operation of a changeset touches (REQ-006-43, H24; design 006 « Opérations
//! rendues », families 1 to 6): the ground on which an operation is served as written or
//! masked. Nothing here reads the store or asks a right: [`touched`] says, from the
//! operation alone, its family, the object it writes, the objects it places it in and the
//! objects it cites; [`chains`] follows its local references to the operations that
//! create them.
//!
//! The match of [`touched`] names every variant of
//! [`Operation`]: an operation added to the service has no family until it is given one
//! here.

use std::collections::{BTreeMap, BTreeSet};

use kartenn_service::operations::{
    BindingScope, DeclarationInput, ObjectKind, ObligationInput, Operation, RawInput, Ref,
};
use uuid::Uuid;

/// The family of an operation: what its readability is judged on. The families 3 (a
/// reference by `local`) and 4 (an object cited without being written) of the design are
/// not kinds of operations but of references: [`chains`] and [`Touched::cited`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Family {
    /// Family 1: written on an existing object of the core or of a module, read at the
    /// dates of the read, then where it lived.
    Existing,
    /// Family 2: creates an object, judged on the placement it names, applied or not
    /// (Q-H24-5, Q-H24-7).
    Creation,
    /// Family 5: declarations of properties, read without a right; never masked.
    Property,
    /// Family 6: administration of the rights, no object of the referential written;
    /// read with `core.rbac.read`.
    Rights,
    /// An operation of a module (the VLANs of the core included) whose members that name
    /// an object are not declared (Q-H24-8): nothing says what it touches, it is masked
    /// for everyone. Its body is never read by its shape: a target named by a text key or
    /// by a bare identifier would leave it in clear. Every operation of a module until
    /// the modules declare their members (task 006-33g3b1b).
    Undeclared,
}

/// What an operation touches. An operation is masked as soon as one object of `target`
/// or `placement` is unreadable, unknown or absent; an object of `cited` or `values` is
/// summarised (`{id}` when unreadable) without masking it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Touched {
    /// Its family.
    pub(crate) family: Family,
    /// The `local` under which it names what it creates ([`Operation::defines`]), an
    /// undeclared operation of a module included: what refers to it is masked with it.
    pub(crate) defines: Option<u32>,
    /// The kind of the object of the referential it creates (family 2). Not
    /// [`Operation::created_kind`]: a declaration and a value of a list, which it names,
    /// are no objects of the referential (family 5, `None` here), and the object of an
    /// operation of a module, which it does not know, is not declared yet.
    pub(crate) creates: Option<ObjectKind>,
    /// The existing object it writes.
    pub(crate) target: Option<Ref>,
    /// The objects it places its object in (`domain`, `parent`).
    pub(crate) placement: Vec<Ref>,
    /// The objects it cites without writing them (family 4): the scope of a binding or of
    /// an obligation, the domains and scopes of a policy, the entity of an attachment, a
    /// value given by `local`.
    pub(crate) cited: Vec<Ref>,
    /// The texts of an assignment that read as identifiers: objects cited when the
    /// property is of type `ref`, which its declaration alone says.
    pub(crate) values: Vec<Uuid>,
}

impl Touched {
    const fn of(family: Family) -> Self {
        Self {
            family,
            defines: None,
            creates: None,
            target: None,
            placement: Vec::new(),
            cited: Vec::new(),
            values: Vec::new(),
        }
    }

    /// An operation on the existing object `id` of kind `kind`. A declaration and a value
    /// of a list are no objects of the referential: family 5, no target.
    fn on(kind: ObjectKind, id: Ref) -> Self {
        match kind {
            ObjectKind::Property | ObjectKind::EnumValue => Self::of(Family::Property),
            ObjectKind::Domain
            | ObjectKind::Prefix
            | ObjectKind::Range
            | ObjectKind::Address
            | ObjectKind::Entity
            | ObjectKind::Site
            | ObjectKind::VlanGroup
            | ObjectKind::Vlan
            | ObjectKind::Module(_) => Self {
                target: Some(id),
                ..Self::of(Family::Existing)
            },
        }
    }

    fn creation(kind: ObjectKind) -> Self {
        Self {
            creates: Some(kind),
            ..Self::of(Family::Creation)
        }
    }

    fn placed(mut self, places: impl IntoIterator<Item = Ref>) -> Self {
        self.placement.extend(places);
        self
    }

    fn citing(mut self, cited: impl IntoIterator<Item = Ref>) -> Self {
        self.cited.extend(cited);
        self
    }

    /// The locals its readability follows: those of its target and placement.
    fn locals(&self) -> impl Iterator<Item = u32> + '_ {
        self.target
            .iter()
            .chain(&self.placement)
            .filter_map(|r| match r {
                Ref::Local(local) => Some(*local),
                Ref::Id(_) => None,
            })
    }
}

/// What `operation` touches. `within` follows the operation it carries.
pub(crate) fn touched(operation: &Operation) -> Touched {
    Touched {
        defines: operation.defines(),
        ..written(operation)
    }
}

/// What `operation` touches, its `local` apart.
fn written(operation: &Operation) -> Touched {
    match operation {
        Operation::Within { operation, .. } => written(operation),
        Operation::Module(_) => Touched::of(Family::Undeclared),

        Operation::CreateDomain { .. } => Touched::creation(ObjectKind::Domain),
        Operation::CreatePrefix { domain, .. } => {
            Touched::creation(ObjectKind::Prefix).placed([*domain])
        }
        Operation::CreateRange { domain, .. } => {
            Touched::creation(ObjectKind::Range).placed([*domain])
        }
        Operation::CreateAddress { domain, .. } => {
            Touched::creation(ObjectKind::Address).placed([*domain])
        }
        Operation::CreateEntity { parent, .. } => {
            Touched::creation(ObjectKind::Entity).placed(*parent)
        }
        Operation::CreateSite { parent, .. } => Touched::creation(ObjectKind::Site).placed(*parent),

        Operation::Close { kind, id, .. }
        | Operation::Expect { kind, id, .. }
        | Operation::Restore { kind, id, .. } => Touched::on(*kind, *id),
        Operation::Rename { kind, id, .. } => Touched::on(kind.kind(), *id),
        Operation::MoveEntity { id, parent, .. } => {
            Touched::on(ObjectKind::Entity, *id).placed(*parent)
        }
        Operation::MoveSite { id, parent, .. } => {
            Touched::on(ObjectKind::Site, *id).placed(*parent)
        }
        Operation::UpdatePrefix { id, domain, .. } => {
            Touched::on(ObjectKind::Prefix, *id).placed(*domain)
        }
        Operation::UpdateAddress { id, domain, .. } => {
            Touched::on(ObjectKind::Address, *id).placed(*domain)
        }
        Operation::UpdateRange { id, domain, .. } => {
            Touched::on(ObjectKind::Range, *id).placed(*domain)
        }
        Operation::BindExternal { object, kind, .. }
        | Operation::ClearProperty { object, kind, .. }
        | Operation::UnassignProperty { object, kind, .. } => Touched::on(*kind, *object),
        Operation::AssignProperty {
            object,
            kind,
            values,
            ..
        } => {
            let mut touched = Touched::on(*kind, *object);
            for value in values {
                match value {
                    RawInput::Local { local } => touched.cited.push(Ref::Local(*local)),
                    RawInput::Text(text) => touched.values.extend(text.parse::<Uuid>()),
                    RawInput::Bool(_) | RawInput::Int(_) | RawInput::External { .. } => {}
                }
            }
            touched
        }

        Operation::DeclareProperty { declaration, .. }
        | Operation::UpdateProperty { declaration, .. } => {
            Touched::of(Family::Property).citing(obliged(declaration))
        }
        Operation::AddEnumValue { .. }
        | Operation::UpdateEnumValue { .. }
        | Operation::SetSensitivity { .. } => Touched::of(Family::Property),
        Operation::AddObligation { scope, .. } | Operation::RemoveObligation { scope, .. } => {
            Touched::of(Family::Property).citing(obligation(scope))
        }

        Operation::SetRole { .. }
        | Operation::CloseRole { .. }
        | Operation::SetGroup { .. }
        | Operation::CloseGroup { .. }
        | Operation::RemoveMember { .. }
        | Operation::Unbind { .. }
        | Operation::SetIdentityState { .. }
        | Operation::AddServiceSecret { .. }
        | Operation::RevokeServiceSecret { .. }
        | Operation::AddMember { .. }
        | Operation::CreateServiceAccount { .. } => Touched::of(Family::Rights),
        Operation::Bind { scope, .. } => Touched::of(Family::Rights).citing(scoped(scope)),
        Operation::AttachIssuer { entity, .. } | Operation::DetachIssuer { entity, .. } => {
            Touched::of(Family::Rights).citing(*entity)
        }
        Operation::SetApprovalPolicy {
            domains, scopes, ..
        } => Touched::of(Family::Rights)
            .citing(domains.iter().copied().map(Ref::Id))
            .citing(scopes.iter().filter_map(scoped)),
    }
}

/// The object a scope of the rights names.
const fn scoped(scope: &BindingScope) -> Option<Ref> {
    match scope {
        BindingScope::Global => None,
        BindingScope::Entity { id }
        | BindingScope::Site { id }
        | BindingScope::Domain { id }
        | BindingScope::Prefix { id } => Some(*id),
    }
}

/// The object the scope of an obligation names.
const fn obligation(scope: &ObligationInput) -> Option<Ref> {
    match scope {
        ObligationInput::Domain { id } | ObligationInput::Entity { id } => Some(Ref::Id(*id)),
        ObligationInput::ObjectType { .. } => None,
    }
}

/// The objects the obligations of a declaration name.
fn obliged(declaration: &DeclarationInput) -> impl Iterator<Item = Ref> + '_ {
    declaration.obligations.iter().filter_map(obligation)
}

/// Where the local references of an operation lead (family 3).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Chain {
    /// The ranks of the operations that create the objects it reaches through `local`,
    /// followed to the end, in order: it is readable only if each of them is.
    pub(crate) through: Vec<usize>,
    /// One of these locals is created by no operation of the changeset: the object is
    /// unknown.
    pub(crate) dangling: bool,
}

/// The chain of each operation of a changeset, at its rank: the locals of its target and
/// placement, then those of the operations that create them, until existing objects. A
/// local several operations define (refused at submission) leads to each of them; an
/// operation that refers to itself, or a cycle, ends where it began.
pub(crate) fn chains(touched: &[Touched]) -> Vec<Chain> {
    let mut creators: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
    for (rank, operation) in touched.iter().enumerate() {
        if let Some(local) = operation.defines {
            creators.entry(local).or_default().push(rank);
        }
    }
    (0..touched.len())
        .map(|rank| {
            let mut dangling = false;
            let mut seen = BTreeSet::from([rank]);
            let mut pending = vec![rank];
            while let Some(at) = pending.pop() {
                for local in touched[at].locals() {
                    match creators.get(&local) {
                        Some(found) => {
                            for &creator in found {
                                if seen.insert(creator) {
                                    pending.push(creator);
                                }
                            }
                        }
                        None => dangling = true,
                    }
                }
            }
            seen.remove(&rank);
            Chain {
                through: seen.into_iter().collect(),
                dangling,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::operation::tests::{name, samples};

    const ID: &str = "0190a000-0000-7000-8000-000000000001";
    const OTHER: &str = "0190a000-0000-7000-8000-000000000002";

    fn id(text: &str) -> Ref {
        Ref::Id(text.parse().unwrap())
    }

    fn of(sample: Value) -> Touched {
        let operation: Operation = serde_json::from_value(sample).unwrap();
        touched(&operation)
    }

    /// The family of each sample of `operation.rs`, in its order: one operation of each
    /// variant at least, none without a family.
    #[test]
    fn rendered_each_operation_has_its_family() {
        use Family::{Creation, Existing, Property, Rights};
        let expected = [
            ("within", Creation),
            ("create_domain", Creation),
            ("create_prefix", Creation),
            ("create_range", Creation),
            ("create_address", Creation),
            ("set_role", Rights),
            ("close_role", Rights),
            ("set_group", Rights),
            ("close_group", Rights),
            ("add_member", Rights),
            ("add_member", Rights),
            ("remove_member", Rights),
            ("bind", Rights),
            ("unbind", Rights),
            ("attach_issuer", Rights),
            ("detach_issuer", Rights),
            ("set_identity_state", Rights),
            ("create_service_account", Rights),
            ("add_service_secret", Rights),
            ("revoke_service_secret", Rights),
            ("set_approval_policy", Rights),
            ("restore", Property),
            ("bind_external", Existing),
            ("create_entity", Creation),
            ("create_site", Creation),
            ("move_entity", Existing),
            ("move_site", Existing),
            ("set_sensitivity", Property),
            ("rename", Existing),
            ("declare_property", Property),
            ("update_property", Property),
            ("add_enum_value", Property),
            ("update_enum_value", Property),
            ("assign_property", Existing),
            ("clear_property", Existing),
            ("unassign_property", Existing),
            ("expect", Existing),
            ("close", Property),
            ("update_prefix", Existing),
            ("update_address", Existing),
            ("update_range", Existing),
            ("create_vlan_group", Family::Undeclared),
            ("update_vlan_group", Family::Undeclared),
            ("create_vlan", Family::Undeclared),
            ("update_vlan", Family::Undeclared),
            ("close", Existing),
            ("kit.make_thing", Family::Undeclared),
            ("close", Existing),
            ("add_obligation", Property),
            ("remove_obligation", Property),
        ];
        // The two operations the samples of the mirror leave out.
        let obligations = [
            json!({"op": "add_obligation", "property": {"id": ID}, "scope": "domain",
                "id": OTHER}),
            json!({"op": "remove_obligation", "property": {"id": ID},
                "scope": "object_type", "kind": "prefix"}),
        ];
        let mut variants = BTreeSet::new();
        let found: Vec<(String, Family)> = samples()
            .into_iter()
            .chain(obligations)
            .map(|sample| {
                let op = sample["op"].as_str().unwrap().to_owned();
                let operation: Operation = serde_json::from_value(sample).unwrap();
                variants.insert(name(&operation));
                (op, touched(&operation).family)
            })
            .collect();
        let expected: Vec<(String, Family)> = expected
            .into_iter()
            .map(|(op, family)| (op.to_owned(), family))
            .collect();
        assert_eq!(found, expected);
        assert_eq!(
            variants.len(),
            43,
            "one sample per variant of the operations of the service"
        );
    }

    #[test]
    fn rendered_a_creation_names_its_kind_its_local_and_its_placement() {
        let prefix = of(
            json!({"op": "create_prefix", "local": 2, "domain": {"local": 1},
            "prefix": "10.0.0.0/8", "nature": "container", "point_to_point": false,
            "anycast": false}),
        );
        assert_eq!(
            prefix,
            Touched {
                defines: Some(2),
                creates: Some(ObjectKind::Prefix),
                placement: vec![Ref::Local(1)],
                ..Touched::of(Family::Creation)
            }
        );
        // An object without a placement: a domain, a root entity.
        let domain = of(json!({"op": "create_domain", "local": null, "slug": "lab"}));
        assert_eq!(
            (domain.creates, domain.placement.len(), domain.defines),
            (Some(ObjectKind::Domain), 0, None)
        );
        let root = of(json!({"op": "create_site", "local": 9, "slug": "s"}));
        assert_eq!(root.placement, vec![]);
        let child = of(json!({"op": "create_entity", "local": 7, "slug": "e",
            "parent": {"id": ID}}));
        assert_eq!(child.placement, vec![id(ID)]);
        // `within` follows the operation it carries.
        let within = of(json!({"op": "within", "period": {"start": 1, "end": 2},
            "operation": {"op": "create_address", "local": 4, "domain": {"id": ID},
                "address": "192.0.2.1", "usage": "gateway"}}));
        assert_eq!(
            (within.creates, within.defines, within.placement),
            (Some(ObjectKind::Address), Some(4), vec![id(ID)])
        );
    }

    #[test]
    fn rendered_an_operation_on_an_object_names_it_and_where_it_places_it() {
        let moved = of(json!({"op": "update_prefix", "id": {"id": ID}, "domain": {"id": OTHER}}));
        assert_eq!(
            (moved.family, moved.target, moved.placement, moved.creates),
            (Family::Existing, Some(id(ID)), vec![id(OTHER)], None)
        );
        let kept = of(json!({"op": "move_entity", "id": {"local": 3}}));
        assert_eq!((kept.target, kept.placement), (Some(Ref::Local(3)), vec![]));
        let closed = of(json!({"op": "close", "kind": "kit.thing", "id": {"id": ID}}));
        assert_eq!(closed.target, Some(id(ID)));
        // A declaration is no object of the referential: nothing to read.
        let declaration = of(json!({"op": "close", "kind": "property", "id": {"id": ID}}));
        assert_eq!(declaration, Touched::of(Family::Property));
    }

    #[test]
    fn rendered_cited_objects_are_apart_from_the_objects_written() {
        // The values of an assignment: a local, and a text that reads as an identifier.
        let assigned = of(json!({"op": "assign_property", "object": {"id": ID},
            "kind": "prefix", "property": {"local": 3},
            "values": [OTHER, {"local": 5}, "x", 4, true]}));
        assert_eq!(
            assigned,
            Touched {
                target: Some(id(ID)),
                cited: vec![Ref::Local(5)],
                values: vec![OTHER.parse().unwrap()],
                ..Touched::of(Family::Existing)
            }
        );
        // The rights write no object of the referential: scopes, domains and entities
        // are cited.
        let bound = of(json!({"op": "bind", "local": 5, "group": "g", "role": "r",
            "scope": {"kind": "entity", "id": {"local": 2}}}));
        assert_eq!(
            bound,
            Touched {
                defines: Some(5),
                cited: vec![Ref::Local(2)],
                ..Touched::of(Family::Rights)
            }
        );
        let policy = of(
            json!({"op": "set_approval_policy", "name": "p", "domains": [ID],
            "scopes": [{"kind": "global"}, {"kind": "prefix", "id": {"id": OTHER}}],
            "property_keys": [], "author_roles": [], "author_groups": [],
            "bound_roles": [], "module_triggers": [], "enabled": true}),
        );
        assert_eq!(policy.cited, vec![id(ID), id(OTHER)]);
        let attached = of(json!({"op": "attach_issuer", "issuer": "i", "entity": {"id": ID}}));
        assert_eq!(
            (attached.family, attached.cited),
            (Family::Rights, vec![id(ID)])
        );
        // The scope of an obligation, alone or in a declaration.
        let obliged = of(json!({"op": "add_obligation", "property": {"id": OTHER},
            "scope": "domain", "id": ID}));
        assert_eq!(
            (obliged.family, obliged.cited),
            (Family::Property, vec![id(ID)])
        );
        let declared = of(json!({"op": "declare_property", "local": 3, "key": "env",
            "type": "bool", "cardinality": "single", "carriers": ["prefix"],
            "obligations": [{"scope": "entity", "id": ID},
                {"scope": "object_type", "kind": "prefix"}]}));
        assert_eq!(
            (declared.defines, declared.cited, declared.target),
            (Some(3), vec![id(ID)], None)
        );
    }

    #[test]
    fn rendered_a_module_operation_is_undeclared_whatever_its_body_holds() {
        // A known operation that names no object at all: still nothing declared.
        let made = of(json!({"op": "kit.make_thing", "name": "x"}));
        assert_eq!(made, Touched::of(Family::Undeclared));
        // Its references are not read by their shape, a text key and a bare identifier
        // no more: none becomes a target, a placement or a cited object.
        let thing = of(json!({"op": "kit.touch_thing", "id": {"id": ID},
            "parts": [{"local": 2}, {"kind": "address", "id": {"id": OTHER}}],
            "key": "prod", "existing": OTHER}));
        assert_eq!(thing, Touched::of(Family::Undeclared));
        // The VLANs of the core are planned by a handler like a module: the same, and
        // the local they define is kept, for what refers to it.
        let group = of(json!({"op": "create_vlan_group", "local": 1, "slug": "g",
            "anchor": {"domain": {"id": ID}}, "vid_min": 1, "vid_max": 10,
            "owner": {"local": 4}}));
        assert_eq!(
            group,
            Touched {
                defines: Some(1),
                ..Touched::of(Family::Undeclared)
            }
        );
        let within = of(json!({"op": "within", "period": {"start": 1, "end": 2},
            "operation": {"op": "kit.make_thing", "local": 3, "name": "x"}}));
        assert_eq!(
            within,
            Touched {
                defines: Some(3),
                ..Touched::of(Family::Undeclared)
            }
        );
    }

    fn entity(local: u32, parent: u32) -> Value {
        json!({"op": "create_entity", "local": local, "slug": "e",
            "parent": {"local": parent}})
    }

    #[test]
    fn rendered_chains_end_on_a_cycle_a_self_reference_and_follow_every_creator() {
        let chain = |through: &[usize], dangling| Chain {
            through: through.to_vec(),
            dangling,
        };
        let chains_of = |operations: Vec<Value>| {
            let touched: Vec<Touched> = operations.into_iter().map(of).collect();
            chains(&touched)
        };
        // A cycle of two, entered from outside: each reaches the other, never itself.
        assert_eq!(
            chains_of(vec![entity(1, 2), entity(2, 1), entity(3, 1)]),
            vec![
                chain(&[1], false),
                chain(&[0], false),
                chain(&[0, 1], false)
            ]
        );
        // An operation that refers to the local it defines.
        assert_eq!(chains_of(vec![entity(1, 1)]), vec![chain(&[], false)]);
        // A local defined twice leads to both, and through each of them.
        assert_eq!(
            chains_of(vec![
                json!({"op": "create_domain", "local": 1, "slug": "a"}),
                entity(2, 9),
                entity(2, 1),
                json!({"op": "move_site", "id": {"id": ID}, "parent": {"local": 2}}),
            ]),
            vec![
                chain(&[], false),
                chain(&[], true),
                chain(&[0], false),
                chain(&[0, 1, 2], true),
            ]
        );
        // Through an undeclared operation of a module: the chain names its rank, which
        // masks what refers to it.
        assert_eq!(
            chains_of(vec![
                json!({"op": "create_vlan", "local": 4, "group": {"local": 5}, "vid": 10}),
                json!({"op": "close", "kind": "vlan", "id": {"local": 4}}),
            ]),
            vec![chain(&[], false), chain(&[0], false)]
        );
    }

    #[test]
    fn rendered_chains_of_locals_lead_to_the_operations_that_create_them() {
        let operations = [
            json!({"op": "create_domain", "local": 1, "slug": "lab"}),
            json!({"op": "create_prefix", "local": 2, "domain": {"local": 1},
                "prefix": "192.0.2.0/24", "nature": "network", "point_to_point": false,
                "anycast": false}),
            // Through the prefix, then its domain.
            json!({"op": "assign_property", "object": {"local": 2}, "kind": "prefix",
                "property": {"local": 6}, "values": [{"local": 7}]}),
            // An existing object ends the chain at once.
            json!({"op": "close", "kind": "prefix", "id": {"id": ID}}),
            // A local no operation creates.
            json!({"op": "create_address", "local": 3, "domain": {"local": 9},
                "address": "192.0.2.1", "usage": "gateway"}),
            // Defined after its use.
            json!({"op": "create_site", "local": 4, "slug": "s", "parent": {"local": 5}}),
            json!({"op": "create_site", "local": 5, "slug": "t"}),
            // The local of a property or of a value cited is not followed: a declaration
            // is read without a right, a cited object does not mask.
            json!({"op": "declare_property", "local": 6, "key": "env", "type": "bool",
                "cardinality": "single", "carriers": ["prefix"]}),
            json!({"op": "bind", "local": 8, "group": "g", "role": "r",
                "scope": {"kind": "domain", "id": {"local": 1}}}),
        ];
        let touched: Vec<Touched> = operations.into_iter().map(of).collect();
        let found = chains(&touched);
        let chain = |through: &[usize], dangling| Chain {
            through: through.to_vec(),
            dangling,
        };
        assert_eq!(
            found,
            vec![
                chain(&[], false),
                chain(&[0], false),
                chain(&[0, 1], false),
                chain(&[], false),
                chain(&[], true),
                chain(&[6], false),
                chain(&[], false),
                chain(&[], false),
                chain(&[], false),
            ]
        );
    }
}
