use std::{convert, iter::Enumerate};

// [string] -> {string, string, string} -> {string, relation, note} -> 

#[derive(Debug)]
struct Note {
    text: String,
}


#[derive(Debug)]
struct Relation<'a>{
    note_first: &'a Note,
    note_second: &'a Note,
}

#[derive(Debug)]
struct RelationInfo<'a>{
    name: String,
    registry: Vec<Relation<'a>>,

}
#[derive(Debug)]
struct ArgsNoteCreate<T, R, F> {
    text: T,
    relation: R,
    father: F,
}
type ArgsRaw = ArgsNoteCreate<Option<String>, Option<String>, Option<String>>;
type Args <'a> = ArgsNoteCreate<Option<String>, Option<&'a RelationInfo<'a>>, Option<&'a Note>>; // FIXME:
// se args sair de escopo as relations são liberadas?

fn parse_note_creation() -> ArgsRaw {
    let mut result: ArgsRaw = ArgsRaw { text: None, relation: None, father: None };
    let mut argwhat: u8 = 0; 

    for (i, arg) in std::env::args().enumerate(){
        dbg!(&arg);
        if i == 0 { continue; } // skip default first argument, which is the executable path
        if arg == "-"{
            argwhat+=1;
            continue;
        }
        if argwhat == 2{
            result.father = Some(arg.clone()); 
        }
        if argwhat == 1{
            result.relation = Some(arg.clone());
        }
        if argwhat == 0{
            match &mut result.text {
                Some(t) => t.push_str(arg.as_str().clone()),
                None => result.text = Some("".to_owned()),
            }
        }

    }

    result
}
//fn get_note_creation_args<'a>(args: ArgsRaw) -> Args<'a>{
//    let mut result: Args;
//
//    result.text = args.text;
//    result.relation = match args.relation { Some(y) => , None => None};
//    result.father = match args.relation { Some(y) => y, None => notes_a}
//
//    dbg!(result);
//    result
//}
//
fn main() {
    let mut notes_all: Vec<Note> = Vec::new();
    let mut relations_info_all: Vec<RelationInfo> = Vec::new();


    let args_raw = parse_note_creation();

    println!("note: {:?}", args_raw.text);
    println!("relation: {:?}", args_raw.relation);
    println!("father: {:?}", args_raw.father);


    if args_raw.text == None {
        println!("note needs some text to be created");
        return;
    }
    //if args_raw.relation == None {
    //    println!("note needs a relation to be created");
    //    return;
    //}
    //if args_raw.father == None {
    //    println!("note needs a father to be created");
    //    return;
    //}
    //
    

    // FIXME: é melhor verificar isso quando ja tiver os objetos, pq como objeto pode ser invalido
    // vai ter q verificar isso dnv. mas como parsear os argumentos se não tem certeza se existem?
    if (args_raw.father.is_none() && args_raw.relation.is_some()) ||
        (args_raw.relation == None){
        println!("both father and relation should be specified, or none");
        return;

    }


    
    let father_index: usize = match args_raw.father.unwrap().parse(){
        Ok(v) => v,
        Err(e) => {
            println!("father index must be an integer");
            return;
        }
    };
    let relation_name: String = args_raw.relation.unwrap();
    

        

    let father = notes_all.get(father_index);
    let relation_kind = relations_info_all.iter().find(|&x| x.name == relation_name);

    if (father.is_none() && relation_kind.is_some()) || relation_kind.is_none() {
        println!("relation xor father doesnt exist");
        return;
    }

    let args: Args = Args { 
        text: args_raw.text,
        relation: relation_kind, 
        father: father,
    };

    println!("note: {:?}", args.text);
    println!("relation: {:?}", args.relation);
    println!("father: {:?}", args.father);


    let note = Note { text: args.text.unwrap() };
    let relation = Relation { note_first: father.unwrap(), note_second: &note };

    dbg!(&note);
    dbg!(&relation);

    notes_all.push(note);
    relation_kind.unwrap().registry.push(relation);
    
    

    // qual datastructure usar pra guardar as notas sem reallocar o vetor o tempo inteiro?
    // lista encadeada: o encadeamento representaria oq? se for a relação text-after, e quanto as
    // notas fora 

    // TODO: como manter a referencia de relation pra note e manter editando note fora dela?

}

