// SPDX-License-Identifier: AGPL-3.0-or-later
//! The same action runs the same command in every context.
//!
//! WHAT: the test walks the catalogue of the actions and the five contexts
//!       of the binding table and resolves the binding of every action.
//! WHY: FR-101 asks that the key binding, the pointer, the touch gesture, the
//!       D-pad and the controller reach the same actions, and that the command
//!       that runs is the same in every case. The input layer translates an
//!       event of the device into the identifier of the action — and the
//!       identifier alone decides what happens. A context that binds an
//!       action to something else would run another command.
//! EXAMPLE:
//! cargo test -p phaircommander-ui --test the_same_action_runs_the_same_command_in_every_context -- --exact

#![allow(clippy::unwrap_used, clippy::expect_used)]

use phaircommander_ui::keymap_view::defaults::default_bindings;
use phaircommander_ui::{Action, Binding, Context, InputEvent, KeymapView};

/// The keys that the surfaces share on purpose.
///
/// WHY: the same key carries different commands on different surfaces — F3
///       opens the viewer in the panel, searches forward in the viewer and
///       jumps to the next conflict in the rename dialog; the double click
///       opens the file in the panel and closes the viewer in the viewer. The
///       surface with the focus decides, and the binding table alone cannot
///       know it. The reference describes the rule in docs/KEYMAP.md.
const GEMEINSAM: [&str; 3] = ["F3", "Shift+F3", "double-click"];

/// The event of the input layer that carries a binding.
fn event_of(binding: &Binding) -> InputEvent {
    match binding {
        Binding::Key(stroke) => InputEvent::Key(*stroke),
        Binding::Pointer(event) => InputEvent::Pointer(*event),
        Binding::Gesture(gesture) => InputEvent::Gesture(*gesture),
        Binding::Controller(button) => InputEvent::Controller(*button),
        Binding::Palette(entry) => InputEvent::Palette(entry.clone()),
    }
}

#[test]
fn the_same_action_runs_the_same_command_in_every_context() {
    // arrange
    let view = KeymapView::with_defaults(&default_bindings())
        .unwrap_or_else(|error| panic!("the defaults should be readable: {error}"));

    // act, assert
    for context in Context::all() {
        for action in Action::all() {
            let binding = view.binding_for(context, *action).unwrap_or_else(|| {
                panic!(
                    "the action {} is not bound in the context {context}",
                    action.id()
                )
            });

            if GEMEINSAM.contains(&binding.to_binding().as_str()) {
                // The key is shared between the surfaces on purpose — the
                // surface with the focus decides there.
                continue;
            }

            let resolved = view
                .resolve(context, &event_of(binding))
                .unwrap_or_else(|| {
                    panic!(
                        "the binding {binding:?} of {} triggers nothing in the context {context}",
                        action.id()
                    )
                });
            assert_eq!(
                resolved.id(),
                action.id(),
                "the binding {binding:?} runs another command in the context {context}"
            );
        }
    }

    // WHY: the catalogue of the repository has no accidental conflict — the
    //       only shared bindings are the keys of the surfaces, and the
    //       reference names them.
    for conflict in view.conflicts() {
        let bindung = conflict.binding().to_binding();
        assert!(
            GEMEINSAM.contains(&bindung.as_str()),
            "the binding {bindung} is shared by two actions without a reason"
        );
    }
}
