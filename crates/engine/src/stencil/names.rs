//! **The display names of the built-in stencils and masters** (ours, owner 2026-11-28): the words a person reads are written here and nowhere else,
//! keyed by the stable ids that drawings, `stencil.list` and `shape.drop` use, so that a translation reads them by id. A name is also the `Name` and `NameU` of the master a drawing is
//! given, and one of the words `shape.drop` finds a master by: a change of it is a change of those too. Names are plain words for the figures; vendor, product, brand and coined names
//! stay as they are.

/// `(stencil id, display name)` of every registered built-in stencil, shipped or not, in catalogue order.
pub const STENCIL_NAMES: [(&str, &str); 20] = [
    ("basic", "Basic Shapes"),
    ("flowchart", "Basic Flowchart"),
    ("decorative", "Decorative Shapes"),
    ("arrows", "Arrow Shapes"),
    ("gane-sarson", "Gane-Sarson"),
    ("cross-functional", "Cross-Functional Flowchart Shapes"),
    ("orgchart", "Organization Chart Shapes"),
    ("uml-class", "UML Class"),
    ("uml-usecase", "UML Use Case"),
    ("uml-sequence", "UML Sequence"),
    ("uml-activity", "UML Activity"),
    ("uml-state", "UML State Machine"),
    ("uml-component", "UML Component and Deployment"),
    ("bpmn", "BPMN Shapes"),
    ("c4", "C4 Model"),
    ("network", "Network Devices"),
    ("computers", "Computers and Devices"),
    ("cloud", "Cloud Services"),
    ("crows-foot", "Crow's Foot Database Notation"),
    ("chen", "Chen's Database Notation"),
];

/// `(master id, display name)` of every built-in master, the hidden line ends included, in catalogue order.
pub const MASTER_NAMES: [(&str, &str); 175] = [
    ("rectangle", "Rectangle"),
    ("square", "Square"),
    ("ellipse", "Ellipse"),
    ("circle", "Circle"),
    ("triangle", "Triangle"),
    ("right_triangle", "Right Triangle"),
    ("diamond", "Diamond"),
    ("pentagon", "Pentagon"),
    ("hexagon", "Hexagon"),
    ("octagon", "Octagon"),
    ("parallelogram", "Parallelogram"),
    ("trapezoid", "Trapezoid"),
    ("process", "Process"),
    ("decision", "Decision"),
    ("terminator", "Terminator"),
    ("data", "Data"),
    ("document", "Document"),
    ("multiple_documents", "Multiple Documents"),
    ("predefined_process", "Predefined Process"),
    ("manual_input", "Manual Input"),
    ("manual_operation", "Manual Operation"),
    ("preparation", "Preparation"),
    ("on_page_reference", "On-Page Reference"),
    ("off_page_reference", "Off-Page Reference"),
    ("database", "Database"),
    ("internal_storage", "Internal Storage"),
    ("delay", "Delay"),
    ("display", "Display"),
    ("summing_junction", "Summing Junction"),
    ("or", "Or"),
    ("decorative.star-5", "5-Point Star"),
    ("decorative.star-6", "6-Point Star"),
    ("decorative.star-8", "8-Point Star"),
    ("decorative.burst", "Burst"),
    ("decorative.heart", "Heart"),
    ("decorative.lightning-bolt", "Lightning Bolt"),
    ("decorative.cross", "Cross"),
    ("decorative.ribbon", "Ribbon"),
    ("arrows.right", "Right Arrow"),
    ("arrows.left", "Left Arrow"),
    ("arrows.up", "Up Arrow"),
    ("arrows.down", "Down Arrow"),
    ("arrows.left-right", "Left-Right Arrow"),
    ("arrows.up-down", "Up-Down Arrow"),
    ("arrows.four-way", "Four-Way Arrow"),
    ("arrows.bent", "Bent Arrow"),
    ("gane-sarson.interface", "Interface"),
    ("gane-sarson.process", "Process"),
    ("gane-sarson.data-store", "Data Store"),
    ("gane-sarson.data-flow", "Data Flow"),
    ("xfunc.swimlane", "Swimlane"),
    ("xfunc.separator", "Separator"),
    ("orgchart.executive", "Executive"),
    ("orgchart.manager", "Manager"),
    ("orgchart.position", "Position"),
    ("orgchart.assistant", "Assistant"),
    ("orgchart.consultant", "Consultant"),
    ("orgchart.vacancy", "Vacancy"),
    ("uml-class.class", "Class"),
    ("uml-class.interface", "Interface"),
    ("uml-class.enumeration", "Enumeration"),
    ("uml-class.package", "Package"),
    ("uml-class.data-type", "Data Type"),
    ("uml-class.object", "Object"),
    ("uml-class.note", "Note"),
    ("uml-class.association", "Association"),
    ("uml-class.directed-association", "Directed Association"),
    ("uml-class.aggregation", "Aggregation"),
    ("uml-class.composition", "Composition"),
    ("uml-class.generalization", "Generalization"),
    ("uml-class.realization", "Realization"),
    ("uml-class.dependency", "Dependency"),
    ("uml-class.note-link", "Note Link"),
    ("uml-usecase.actor", "Actor"),
    ("uml-usecase.use-case", "Use Case"),
    ("uml-usecase.subject", "Subject"),
    ("uml-usecase.note", "Note"),
    ("uml-usecase.association", "Association"),
    ("uml-usecase.include", "Include"),
    ("uml-usecase.extend", "Extend"),
    ("uml-usecase.generalization", "Generalization"),
    ("uml-usecase.note-link", "Note Link"),
    ("uml-sequence.lifeline", "Lifeline"),
    ("uml-sequence.actor-lifeline", "Actor Lifeline"),
    ("uml-sequence.activation", "Activation"),
    ("uml-sequence.fragment", "Combined Fragment"),
    ("uml-sequence.destruction", "Destruction"),
    ("uml-sequence.operand-separator", "Operand Separator"),
    ("uml-sequence.interaction-use", "Interaction Use"),
    ("uml-sequence.note", "Note"),
    ("uml-sequence.message", "Message"),
    ("uml-sequence.async-message", "Asynchronous Message"),
    ("uml-sequence.reply-message", "Reply Message"),
    ("uml-sequence.create-message", "Create Message"),
    ("uml-sequence.self-message", "Self Message"),
    ("uml-sequence.note-link", "Note Link"),
    ("bpmn.task", "Task"),
    ("bpmn.gateway", "Gateway"),
    ("bpmn.start-event", "Start Event"),
    ("bpmn.end-event", "End Event"),
    ("bpmn.intermediate-event", "Intermediate Event"),
    ("bpmn.sub-process", "Sub-Process"),
    ("bpmn.expanded-sub-process", "Expanded Sub-Process"),
    ("bpmn.call-activity", "Call Activity"),
    ("bpmn.data-object", "Data Object"),
    ("bpmn.data-store", "Data Store"),
    ("bpmn.message", "Message"),
    ("bpmn.group", "Group"),
    ("bpmn.text-annotation", "Text Annotation"),
    ("bpmn.pool", "Pool"),
    ("bpmn.lane", "Lane"),
    ("bpmn.sequence-flow", "Sequence Flow"),
    ("bpmn.message-flow", "Message Flow"),
    ("bpmn.association", "Association"),
    ("bpmn.data-association", "Data Association"),
    ("c4.person", "Person"),
    ("c4.software-system", "Software System"),
    ("c4.container", "Container"),
    ("c4.component", "Component"),
    ("c4.database-container", "Database Container"),
    ("c4.queue-container", "Queue Container"),
    ("c4.boundary", "Boundary"),
    ("c4.deployment-node", "Deployment Node"),
    ("c4.infrastructure-node", "Infrastructure Node"),
    ("c4.title", "Diagram Title"),
    ("c4.key", "Key"),
    ("c4.relationship", "Relationship"),
    ("network.router", "Router"),
    ("network.switch", "Switch"),
    ("network.firewall", "Firewall"),
    ("network.cloud", "Cloud"),
    ("network.wireless-access-point", "Wireless Access Point"),
    ("network.load-balancer", "Load Balancer"),
    ("network.modem", "Modem"),
    ("network.internet", "Internet"),
    ("network.ethernet", "Ethernet"),
    ("network.ring-network", "Ring Network"),
    ("network.comm-link", "Comm-link"),
    ("network.link", "Network Link"),
    ("computers.server", "Server"),
    ("computers.desktop", "Desktop"),
    ("computers.laptop", "Laptop"),
    ("computers.database-server", "Database Server"),
    ("computers.web-server", "Web Server"),
    ("computers.file-server", "File Server"),
    ("computers.mail-server", "Mail Server"),
    ("computers.application-server", "Application Server"),
    ("computers.print-server", "Print Server"),
    ("computers.rack-server", "Rack Server"),
    ("computers.tablet", "Tablet"),
    ("computers.mobile-phone", "Mobile Phone"),
    ("computers.telephone", "Telephone"),
    ("computers.printer", "Printer"),
    ("computers.storage", "Storage"),
    ("computers.user", "User"),
    ("crows-foot.entity", "Entity"),
    ("crows-foot.entity-with-keys", "Entity with Keys"),
    ("crows-foot.note", "Note"),
    ("crows-foot.relationship", "Relationship"),
    ("crows-foot.one-to-one", "One to One"),
    ("crows-foot.one-to-many", "One to Many"),
    ("crows-foot.many-to-many", "Many to Many"),
    ("crows-foot.note-link", "Note Link"),
    ("chen.entity", "Entity"),
    ("chen.relationship", "Relationship"),
    ("chen.attribute", "Attribute"),
    ("chen.key-attribute", "Key Attribute"),
    ("chen.weak-entity", "Weak Entity"),
    ("chen.associative-entity", "Associative Entity"),
    ("chen.identifying-relationship", "Identifying Relationship"),
    ("chen.multivalued-attribute", "Multivalued Attribute"),
    ("chen.derived-attribute", "Derived Attribute"),
    ("chen.link", "Link"),
    ("chen.total-participation", "Total Participation"),
    ("line-end.filled-diamond", "Filled Diamond"),
];

/// The display name of the registered stencil `id`; empty for an id the table lacks (a test holds every stencil to a name).
pub(super) const fn stencil(id: &str) -> &'static str {
    named(&STENCIL_NAMES, id)
}

/// The display name of the built-in master `id`; empty for an id the table lacks (a test holds every master to a name).
pub(super) const fn master(id: &str) -> &'static str {
    named(&MASTER_NAMES, id)
}

/// The name a table gives `id`, or nothing: a constant function, so that a specification of a stencil or a master reads its name when it is compiled.
const fn named(mut table: &[(&str, &'static str)], id: &str) -> &'static str {
    while let [(key, name), rest @ ..] = table {
        if same(key.as_bytes(), id.as_bytes()) {
            return name;
        }
        table = rest;
    }
    ""
}

/// Whether two ids are the same bytes (`==` of texts is not a constant function).
const fn same(mut a: &[u8], mut b: &[u8]) -> bool {
    while let ([x, rest_a @ ..], [y, rest_b @ ..]) = (a, b) {
        if *x != *y {
            return false;
        }
        a = rest_a;
        b = rest_b;
    }
    a.is_empty() && b.is_empty()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use std::collections::BTreeSet;

    use super::*;
    use crate::stencil::{MasterSpec, line_ends, registered};

    fn every_master() -> impl Iterator<Item = &'static MasterSpec> {
        registered().iter().flat_map(|stencil| stencil.masters()).chain(line_ends::MASTERS.iter())
    }

    fn lookup(table: &[(&str, &'static str)], id: &str) -> Option<&'static str> {
        table.iter().find(|(key, _)| *key == id).map(|(_, name)| *name)
    }

    #[test]
    fn every_stencil_and_master_takes_its_name_from_the_tables() {
        let stencils =
            registered().iter().filter(|s| lookup(&STENCIL_NAMES, s.id) != Some(s.name)).map(|s| format!("NAME\tstencil\t{}\t{}", s.id, s.name));
        let masters = every_master().filter(|m| lookup(&MASTER_NAMES, m.id) != Some(m.name)).map(|m| format!("NAME\tmaster\t{}\t{}", m.id, m.name));
        let missing: Vec<String> = stencils.chain(masters).collect();
        assert!(missing.is_empty(), "names that are not the tables':\n{}", missing.join("\n"));
    }

    #[test]
    fn the_tables_name_every_id_once_and_nothing_else() {
        let stencils: BTreeSet<&str> = registered().iter().map(|s| s.id).collect();
        let masters: BTreeSet<&str> = every_master().map(|m| m.id).collect();
        for (table, ids) in [(&STENCIL_NAMES[..], stencils), (&MASTER_NAMES[..], masters)] {
            let keys: BTreeSet<&str> = table.iter().map(|(key, _)| *key).collect();
            assert_eq!(keys.len(), table.len(), "an id is named twice");
            assert_eq!(keys, ids);
            assert!(table.iter().all(|(_, name)| !name.trim().is_empty() && *name == name.trim()), "a name is blank or has blanks round it");
        }
    }

    #[test]
    fn a_name_is_found_by_its_whole_id_only() {
        assert_eq!(named(&[("ab", "Both"), ("a", "One")], "a"), "One");
        assert_eq!(named(&[("ab", "Both")], "a"), "");
        assert_eq!(named(&[("a", "One")], "ab"), "");
    }
}
