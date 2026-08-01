use std::fs;
use indexmap::IndexMap;

fn main() {
    let content = fs::read_to_string("target.py").expect("Something's wrong");
    let mut tab_count: usize = 0; //не нужно?
    let mut classes_hier: IndexMap<String, usize> = IndexMap::new(); //лучше целый стек entity hierarchy
    let mut read_inside_class: bool = false;
    let mut read_inside_function: bool = false;

    for (i, line) in content.lines().enumerate(){
        if line.trim().is_empty(){
            continue;
        }
        let actual_tab_count= (line.len() - line.trim_start().len())/4;
        if actual_tab_count > tab_count{ //tab может уменьшаться > 1 за раз, но увеличиться только на 1
            tab_count = actual_tab_count
        }
        else if actual_tab_count < tab_count{
            tab_count = actual_tab_count; 

            if read_inside_class{
                if actual_tab_count < *classes_hier.last().unwrap().1 + 1{
                    classes_hier.pop();
                        if classes_hier.is_empty(){
                        read_inside_class = false
                    }
                }
            }
            if read_inside_class{
                if actual_tab_count < *classes_hier.last().unwrap().1 + 1{
                    classes_hier.pop();
                        if classes_hier.is_empty(){
                        read_inside_class = false
                    }
                }
            }
        }

        
        let mut iter = line.trim_start().split_whitespace();
        let keyword = iter.next().unwrap_or("");
        let name = iter
                .next()
                .unwrap_or("")
                .chars()
                .filter(|c| c.is_alphabetic() || *c == '_') 
                .collect::<String>();

        match keyword{
            "class" => {
                classes_hier.insert(name.to_string(), actual_tab_count);
                read_inside_class = true;
                println!("Tabulation {}, line {}\nNEW Class: {}\n\n", tab_count, i+1, name);
            },
            "def" => {
                if read_inside_class{
                    println!("At the class: {}\nMethod: {}\nTab: {}\n", *classes_hier.last().unwrap().0, name, actual_tab_count)
                }
                else{
                    println!("Tabulation {}, line {}\nFunction: {}\n", tab_count, i+1, name);
                }
                
            },
            "async" =>{
                let new_keyword = keyword.to_string() + " " + &name;
                let new_name = iter.next()
                            .unwrap_or("")
                            .chars()
                            .filter(|c| c.is_alphabetic() || *c == '_') 
                            .collect::<String>();
                if read_inside_class{
                    println!("At the class: {}\nASYNC method: {}\nTab: {}\n", *classes_hier.last().unwrap().0, new_name, actual_tab_count)
                }
                else{
                    println!("Tabulation {}, line {}\nASYNC ({}) function: {}\n", tab_count, i+1, new_keyword, new_name);
                }
            }
            _ => {}
        }
    };
}
