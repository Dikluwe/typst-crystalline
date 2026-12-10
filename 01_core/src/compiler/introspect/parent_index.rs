//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/introspect/parent_index.md
//! @prompt-hash 1027fb8b
//! @layer L1
//! @updated 2026-09-30

use super::*;

/// **P504** — Constrói mapa `Location → Location` do parent imediato a
/// partir da sequência `Start`/`End` de tags. Cada `Start` empilha a sua
/// Location; `End` desempilha. Filhos são registados contra o topo da
/// pilha no momento do seu `Start`.
pub(super) fn build_parent_index(tags: &[Tag]) -> HashMap<Location, Location> {
    use crate::entities::element_payload::ElementPayload;
    use crate::entities::tag::Tag;
    let mut parent_map = HashMap::new();
    let mut stack: Vec<Location> = Vec::new();
    for tag in tags {
        match tag {
            Tag::Start(loc, info) => {
                // P504: só nós locatable reais (Heading, Figure, etc.) são
                // entradas de parentesco. Tags pós-recursão (Labelled,
                // HeadingForToc) reutilizam a mesma Location e não devem
                // sobrescrever o parent do nó real.
                if matches!(
                    info.payload,
                    ElementPayload::Heading { .. }
                        | ElementPayload::NativeElement
                        | ElementPayload::Figure { .. }
                        | ElementPayload::Citation { .. }
                        | ElementPayload::Metadata { .. }
                        | ElementPayload::State { .. }
                        | ElementPayload::StateUpdate { .. }
                        | ElementPayload::Outline
                        | ElementPayload::Bibliography { .. }
                        | ElementPayload::Equation { .. }
                        | ElementPayload::Table { .. }
                        | ElementPayload::CounterUpdate { .. }
                        | ElementPayload::Footnote { .. }
                ) {
                    parent_map.insert(*loc, stack.last().copied());
                }
                stack.push(*loc);
            }
            Tag::End(loc, _) => {
                if let Some(index) = stack.iter().rposition(|open| open == loc) {
                    stack.remove(index);
                }
            }
        }
    }
    parent_map
        .into_iter()
        .filter_map(|(loc, parent)| parent.map(|p| (loc, p)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::{element_info::ElementInfo, element_payload::ElementPayload};

    #[test]
    fn a_footnote_records_its_enclosing_element() {
        let quote = Location::from_raw(1);
        let note = Location::from_raw(2);
        let start = |location, payload| {
            Tag::Start(location, Box::new(ElementInfo { payload, label: None }))
        };
        let tags = vec![
            start(quote, ElementPayload::NativeElement),
            start(note, ElementPayload::Footnote { counter_update: None }),
            Tag::End(note, 0),
            Tag::End(quote, 0),
        ];
        assert_eq!(build_parent_index(&tags).get(&note), Some(&quote));
    }

    #[test]
    fn an_end_below_the_top_leaves_the_stack() {
        let paragraph = Location::from_raw(1);
        let context = Location::from_raw(2);
        let later = Location::from_raw(3);
        let start = |location| {
            Tag::Start(
                location,
                Box::new(ElementInfo {
                    payload: ElementPayload::NativeElement,
                    label: None,
                }),
            )
        };
        let tags = vec![
            start(context),
            start(paragraph),
            Tag::End(context, 0),
            start(later),
            Tag::End(later, 0),
            Tag::End(paragraph, 0),
        ];
        assert_eq!(build_parent_index(&tags).get(&later), Some(&paragraph));
        let tags = vec![
            start(paragraph),
            start(context),
            Tag::End(paragraph, 0),
            Tag::End(context, 0),
            start(later),
            Tag::End(later, 0),
        ];
        assert_eq!(build_parent_index(&tags).get(&later), None);
    }
}
