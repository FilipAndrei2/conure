use std::process::exit;

pub struct Food {
    brand_name: String,
    name: String,
    kcal: f64,
    protein: f64,
    fats: f64,
}

impl Food {
    pub fn new(brand_name: String, name: String, kcal: f64, protein: f64, fats: f64) -> Food {
        return Food {
            brand_name,
            name,
            kcal,
            protein,
            fats,
        };
    }
}

fn print_warning(msg: &str) {
    println!("food: Warning! {}", msg);
}

fn warn_bad_args() {
    print_warning("Bad arguments detected!");
}

fn warn_arg_ignored(field_name: &str, ignored_arg: &str) {
    let msg: String =
        String::from("Field ") + field_name + " given twice. Ignoring argument " + ignored_arg;
    print_warning(msg.as_str());
}

fn print_usage() {
    println!("Usage: food [brand name] [food name] [kcal] [protein] [fats]");
}

fn get_args() -> Vec<String> {
    let args = std::env::args();
    let mut res: Vec<String> = vec![];
    for arg in args {
        res.push(arg);
    }
    return res;
}

fn parse_args(args: Vec<String>) -> Food {
    if args.len() <= 1 {
        print_usage();
        exit(0);
    }
    let mut brand_name: Option<String> = None;
    let mut name: Option<String> = None;
    let mut kcal: Option<f64> = None;
    let mut protein: Option<f64> = None;
    let mut fats: Option<f64> = None;
    for arg in args.iter().enumerate() {
        if arg.0 == 0 {
            brand_name = Some(arg.1.clone());
            continue;
        }
        if arg.0 == 1 {
            name = Some(arg.1.clone());
            continue;
        }
        if arg.1.ends_with("kcal") {
            if kcal != None {
                warn_arg_ignored("kcal", arg.1.as_str());
                continue;
            }
            kcal = Some(arg.1.strip_suffix("kcal").unwrap().parse::<f64>().unwrap());
            continue;
        }
        if arg.1.ends_with("kc") {
            if kcal != None {
                warn_arg_ignored("kcal", arg.1.as_str());
                continue;
            }
            kcal = Some(arg.1.strip_suffix("kc").unwrap().parse::<f64>().unwrap());
            continue;
        }
        if arg.1.ends_with("p") {
            if protein != None {
                warn_arg_ignored("protein", arg.1.as_str());
                continue;
            }
            protein = Some(arg.1.strip_suffix("p").unwrap().parse().unwrap());
            continue;
        }
        if arg.1.ends_with("g") {
            if fats != None {
                warn_arg_ignored("fats", arg.1.as_str());
                continue;
            }
            fats = Some(arg.1.strip_suffix("g").unwrap().parse().unwrap());
            continue;
        }
        if arg.1.ends_with("f") {
            if fats != None {
                warn_arg_ignored("fats", arg.1.as_str());
                continue;
            }
            fats = Some(arg.1.strip_suffix("f").unwrap().parse().unwrap());
            continue;
        }
    }

    if brand_name == None || name == None || kcal == None || protein == None || fats == None {
        warn_bad_args();
        print_usage();
        exit(1);
    }

    return Food::new(
        brand_name.unwrap(),
        name.unwrap(),
        kcal.unwrap(),
        protein.unwrap(),
        fats.unwrap(),
    );
}

fn main() -> () {
    let args = get_args();
    let food = parse_args(args);
    println!(
        "Food: {} {}\nkcal: {}\nprotein: {}\nfats: {}",
        food.brand_name, food.name, food.kcal, food.protein, food.fats
    );

    return ();
}
