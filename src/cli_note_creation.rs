use std::io::stdin;

use crate::model::{ArgsNoteCreate, IArgsNoteCreate, get_relation_info_by_name, note_exists};


pub type ArgsRaw = IArgsNoteCreate<Option<String>, Option<String>, Option<String>>;
pub fn input_note_creation_scan() -> ArgsRaw {
    pub fn strip(str: String) -> String {
        str.strip_suffix("\n").unwrap().to_owned()
    }
    let mut result: ArgsRaw = ArgsRaw { text: None, relation: None, father_index: None };
    
    println!("note:");
    let mut in_note = String::new();
    stdin().read_line(&mut in_note).expect("failed to read line");

    println!("relation:");
    let mut in_relation = String::new();
    stdin().read_line(&mut in_relation).expect("failed to read line");

    println!("father index:");
    let mut in_father_index = String::new();
    stdin().read_line(&mut in_father_index).expect("failed to read line");

    in_note = strip(in_note);
    in_relation = strip(in_relation);
    in_father_index = strip(in_father_index);

    result.text = Some(in_note);
    result.relation = Some(in_relation);
    result.father_index = Some(in_father_index);
    dbg!(&result);

    result
}
pub fn input_note_creation_args(args: &mut impl Iterator<Item = String>) -> ArgsRaw {
    let mut result: ArgsRaw = ArgsRaw { text: None, relation: None, father_index: None };
    let mut argwhat: u8 = 0; 

    for arg in args{
        println!("found a");
        if arg == "-"{
            argwhat+=1;
            continue;
        } else if argwhat == 2{
            result.father_index = Some(arg.clone()); 
        } else if argwhat == 1{
            result.relation = Some(arg.clone());
        } else if argwhat == 0{
            match &mut result.text {
                Some(t) => t.push_str( format!(" {}", arg).as_str()),
                None => result.text = Some(arg.clone()),
            }
        } else {
            return result
        }

    }

    result
}

pub fn validate_note_creation_args<'a>(args_raw: ArgsRaw) -> Result<ArgsNoteCreate, String> {

    let Some(text) = args_raw.text else {
        return Err("note needs some text to be created".to_owned());
    };
    

    let Ok(father_ref) = args_raw.father_index.map(|i| i.parse::<usize>() ).transpose() else {
        return Err("father index must be an integer".to_owned());
    };
        

    // TODO: abstract 'get actual reference by reference' instead of returning the usize
    //let relation_kind = args_raw.relation.map(|r| relations_infos.iter().position(move |x|  x.name == r)).flatten();
    let relation_info = args_raw.relation.map(|x| get_relation_info_by_name(x)).flatten();


    let father_exists: bool = father_ref.is_some_and(|x| note_exists(x));
    //let father_exists = father_index.map(|i| i < notes.iter().count());
    if relation_info.is_some() != father_exists {
        return Err("both father and relation should be specified and exist, or none".to_owned());
    }


    Ok(ArgsNoteCreate { 
        text: text,
        relation: relation_info, 
        father_index: father_ref,
    })
}
