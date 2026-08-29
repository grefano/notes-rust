
// [string] -> {string, string, string} -> {string, relation, note} -> 

#[derive(Debug)]
struct Note {
    text: String,
}

type NoteRef = usize;

#[derive(Debug)]
struct Relation {
    note_first: NoteRef, 
    note_second: NoteRef,
}

#[derive(Debug)]
struct RelationInfo {
    name: String,
    registry: Vec<Relation>,

}
#[derive(Debug)]
struct ArgsNoteCreate<T, R, F> {
    text: T,
    relation: R,
    father_index: F,
}
type ArgsRaw = ArgsNoteCreate<Option<String>, Option<String>, Option<String>>;
type Args <'a> = ArgsNoteCreate<Option<String>, Option<&'a RelationInfo>, Option<usize>>; // FIXME:

fn parse_note_creation() -> ArgsRaw {
    let mut result: ArgsRaw = ArgsRaw { text: None, relation: None, father_index: None };
    let mut argwhat: u8 = 0; 

    for (i, arg) in std::env::args().enumerate(){
        dbg!(&arg);
        if i == 0 { continue; } // skip default first argument, which is the executable path
        if arg == "-"{
            argwhat+=1;
            continue;
        }
        if argwhat == 2{
            result.father_index = Some(arg.clone()); 
        }
        if argwhat == 1{
            result.relation = Some(arg.clone());
        }
        if argwhat == 0{
            match &mut result.text {
                Some(t) => t.push_str(arg.as_str()),
                None => result.text = Some("".to_owned()),
            }
        }

    }

    result
}

fn main() {
    let mut notes_all: Vec<Note> = Vec::new();
    let mut relations_info_all: Vec<RelationInfo> = Vec::new();
    relations_info_all.push(RelationInfo { name: "teste".to_owned(), registry: Vec::new()});

    // creating sample notes
    notes_all.push(Note { text: "note legal 1".to_owned() });
    notes_all.push(Note { text: "aefpoaejfoij 2".to_owned() });
    notes_all.push(Note { text: "vzlm legau 3".to_owned() });

    relations_info_all[0].registry.push(Relation { note_first: 0, note_second: 1 });
    relations_info_all[0].registry.push(Relation { note_first: 1, note_second: 2 });
    



    let args_raw = parse_note_creation();

    println!("note: {:?}", args_raw.text);
    println!("relation: {:?}", args_raw.relation);
    println!("father: {:?}", args_raw.father_index);


    if args_raw.text == None {
        println!("note needs some text to be created");
        return;
    }
    

    // FIXME: é melhor verificar isso quando ja tiver os objetos, pq como objeto pode ser invalido
    // vai ter q verificar isso dnv. mas como parsear os argumentos se não tem certeza se existem?
    if (args_raw.father_index.is_none() && args_raw.relation.is_some()) ||
        (args_raw.relation == None){
        println!("both father and relation should be specified, or none");
        return;

    }

    
    dbg!(&notes_all);
    let father_index = args_raw.father_index.unwrap().parse();
    let Ok(father_index) = father_index else {

        println!("father index must be an integer");
        return;
    };
    let Some(_) = notes_all.get(father_index) else {
        println!("father doesnt exist");
        return;
    };
    let relation_name: String = args_raw.relation.unwrap();
    

        

    let relation_kind = relations_info_all.iter_mut().find(|x| x.name == relation_name);

    let Some(relation_kind) = relation_kind else {
        println!("relation doesnt exist");
        return;
    };
    


    let args: Args = Args { 
        text: args_raw.text,
        relation: Some(relation_kind), 
        father_index: Some(father_index),
    };

    println!("note: {:?}", args.text);
    println!("relation: {:?}", args.relation);
    println!("father: {:?}", args.father_index);

    let note = Note { text: args.text.unwrap() };
    notes_all.push(note);
    //let father = notes_all.get(father_index);
    let father_ref = father_index;

    let note_ref = notes_all.last().unwrap();
    
    let relation = Relation { note_first: father_ref, note_second: notes_all.iter().count()-1 };
    assert!(relation.note_first != relation.note_second);


    dbg!(note_ref);
    dbg!(&relation);


    relation_kind.registry.push(relation);

    

    // qual datastructure usar pra guardar as notas sem reallocar o vetor o tempo inteiro?
    // lista encadeada: o encadeamento representaria oq? se for a relação text-after, e quanto as
    // notas fora 
    // TODO: mostrar todas as relações NOTACRIADA -> outranota

    println!("{:?}", note_ref.text);
    for r in relations_info_all {
        for n in r.registry {
            let note_first = &notes_all[n.note_first];
            let note_second = &notes_all[n.note_second];
            if !std::ptr::eq(note_first, note_ref){
                continue;
            }

            println!("-> {:?}", String::from_iter(note_second.text.chars().skip(0).take(10)));
            
        }

    } 


}

