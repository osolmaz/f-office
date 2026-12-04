use super::{ChildName, Leaf, Model, Most, Outcome};
use crate::model::{Max, Ns, Term, TypeRef};

const N: Option<Ns> = Some(Ns(0));
const URI: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";

/// The child of the local name `local`.
fn child(local: &str) -> ChildName<'_> {
    ChildName {
        ns: N,
        uri: URI,
        local,
    }
}

/// The local name of the element of `leaf`.
fn local(leaf: &Leaf) -> &'static str {
    match leaf {
        Leaf::Element(decl) => decl.local,
        Leaf::Any(_) => "*",
    }
}

/// The short form of each outcome of a run of `model` over the children `locals`, then the
/// elements missing at the end.
fn run(model: &Model, locals: &[&str]) -> (Vec<String>, Vec<&'static str>) {
    let mut run = model.run();
    let outcomes = (locals.iter())
        .map(|name| match run.step(child(name)) {
            Outcome::Fits(leaf) => format!("fits {}", local(&leaf)),
            Outcome::FitsAfter(missing, leaf) => {
                let missing: Vec<&str> = missing.iter().map(local).collect();
                format!("fits {} after {}", local(&leaf), missing.join(","))
            }
            Outcome::Order => "order".to_owned(),
            Outcome::Repeated(Most::Times(times)) => format!("repeated {times}"),
            Outcome::Repeated(Most::Unbounded) => "repeated".to_owned(),
            Outcome::Unexpected => "unexpected".to_owned(),
        })
        .collect();
    (outcomes, run.finish().iter().map(local).collect())
}

/// `a`, an optional `b` up to twice, `c` once or more, then a choice of `d` or `e`.
static SEQUENCE: Term = Term::seq(
    &[
        Term::el(N, "a", TypeRef::Unchecked, 1, Max::Bounded(1)),
        Term::el(N, "b", TypeRef::Unchecked, 0, Max::Bounded(2)),
        Term::el(N, "c", TypeRef::Unchecked, 1, Max::Unbounded),
        Term::choice(
            &[
                Term::el(N, "d", TypeRef::Unchecked, 1, Max::Bounded(1)),
                Term::el(N, "e", TypeRef::Unchecked, 1, Max::Bounded(1)),
            ],
            1,
            Max::Bounded(1),
        ),
    ],
    1,
    Max::Bounded(1),
);

/// `a` and `b`, each at most once in any order, `a` required.
static ALL: Term = Term::all(
    &[
        Term::el(N, "a", TypeRef::Unchecked, 1, Max::Bounded(1)),
        Term::el(N, "b", TypeRef::Unchecked, 0, Max::Bounded(1)),
    ],
    1,
    Max::Bounded(1),
);

#[test]
fn reads_children_in_the_order_and_counts_of_the_model() {
    let model = Model::compile(&SEQUENCE);
    let (outcomes, missing) = run(&model, &["a", "b", "b", "c", "c", "c", "e"]);
    assert_eq!(
        outcomes,
        [
            "fits a", "fits b", "fits b", "fits c", "fits c", "fits c", "fits e"
        ]
    );
    assert_eq!(missing, [] as [&str; 0]);
}

#[test]
fn tells_order_repetition_missing_and_unexpected_children_apart() {
    let model = Model::compile(&SEQUENCE);
    let (outcomes, missing) = run(&model, &["c", "a", "b", "b", "b", "z", "c", "d", "e", "c"]);
    let expected = [
        "fits c after a",
        "order",
        "order",
        "order",
        "order",
        "unexpected",
        "fits c",
        "fits d",
        "unexpected",
        "order",
    ];
    assert_eq!(outcomes, expected);
    assert_eq!(missing, [] as [&str; 0]);
    let (_, missing) = run(&model, &["a"]);
    assert_eq!(missing, ["c", "d"]);
}

#[test]
fn reads_an_all_group_in_any_order_each_child_once() {
    let model = Model::compile(&ALL);
    let (outcomes, missing) = run(&model, &["b", "a", "a", "z"]);
    assert_eq!(outcomes, ["fits b", "fits a", "repeated 1", "unexpected"]);
    assert_eq!(missing, [] as [&str; 0]);
    let (_, missing) = run(&model, &["b"]);
    assert_eq!(missing, ["a"]);
}
