
use std::io;

use crate::{model::*, print_note};

pub struct CtxUI {
    pub selected_note: NoteRef,
}

impl CtxUI {
    pub fn show_notes(&self) {
        let notes = NOTES.lock().unwrap();
        for n in notes.iter() {
            println!("- {}", n.text)

        }
    }
    pub fn create_note(&mut self, args: ArgsNoteCreate) {

        if let Some(n) = create_note(args){
            self.selected_note = n;
        }
    }
    pub fn relation_step(&mut self, step: isize) {
        let notes = NOTES.lock().unwrap();

        let delta = self.selected_note as isize + step;
        self.selected_note = delta.clamp(0, notes.iter().count() as isize - 1) as usize;

        //let relations_infos = RELATIONS_INFOS.lock().unwrap();
        println!("selected {}: {}", self.selected_note, notes[self.selected_note].text);
        //print_notes_by_relation(ctx_ui.selected_note, &notes, &relations_infos[0]);

    }
}




