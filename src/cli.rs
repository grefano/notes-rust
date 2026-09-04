
use crate::{ cli_note_creation::*, model::create_note };

use crate::{ui::CtxUI, cli_menu::*};



//
// parsing arguments
//


fn found_arg_gui(_: &mut impl Iterator<Item = String>) {
    println!("found arg --gui");
}
fn found_arg_note_creation(args: &mut impl Iterator<Item = String>){
    println!("found arg notecreation");

    let args_raw = input_note_creation_args(args);
    let args = validate_note_creation_args(args_raw);
    if let Ok(x) = args {
        create_note(x);
    }
}
#[derive(Debug)]
pub struct CtxOptions {
    pub gui: bool, // as opposed to cli
}

pub fn cli_visitor(args: &mut impl Iterator<Item = String>, ctx_options: &mut CtxOptions){
    while let Some(a) = args.next(){
        dbg!(&a);
        if a == "--gui" {
            ctx_options.gui = true;
            found_arg_gui(args); // 'found' e não 'gui' diretamente pq nao pode entrar no loop infinito agora
        } else {
            found_arg_note_creation(args);
        }

    }



}


//
// loop
//


pub fn cli_loop() {

    let mut ctx_ui = CtxUI { selected_note: 0 };
    loop {
        ui_prompt();
        let in_options = input_option();
        let option = UIOption::try_from(in_options);

        dbg!(&option);


        if let Ok(o) = option {
            dbg!(&o);
            if run_cli_input_option(o, &mut ctx_ui) == false {
                println!("quit");
                return;
            }
        } else {
            println!("invalid option");
        }

    }
}


