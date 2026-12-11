use super::Editor;
use proptest::prelude::*;

proptest! {
    #[test]
    fn undo_redo_round_trip_for_insert_sequences(ops in prop::collection::vec((any::<u8>(), any::<bool>()), 0..80)) {
        let mut editor = Editor::default();
        let initial = editor.doc.clone();
        for (byte, split) in &ops {
            if *split {
                editor.enter();
            } else {
                let ch = match byte % 5 {
                    0 => 'я',
                    1 => 'é',
                    2 => '🙂',
                    3 => ' ',
                    _ => 'x',
                };
                editor.insert_text(&ch.to_string());
            }
        }
        let final_doc = editor.doc.clone();
        while editor.can_undo() {
            prop_assert!(editor.undo());
        }
        prop_assert_eq!(&editor.doc, &initial);
        while editor.can_redo() {
            prop_assert!(editor.redo());
        }
        prop_assert_eq!(&editor.doc, &final_doc);
    }
}
