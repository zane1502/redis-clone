use std::sync::{Arc, Mutex};
use crate::store::Store;

pub fn handle_command(args: Vec<String>, store: &Arc<Mutex<Store>>) -> String {
    if args.is_empty() {
        return "-ERR empty command\r\n".to_string();
    }

    let command = args[0].to_uppercase();
    let mut store = store.lock().unwrap();

    match command.as_str() {
        "SET" => {
            if args.len() < 3 {
                return "-ERR wrong number of arguments for SET\r\n".to_string();
            }
            store.set(args[1].clone(), args[2].clone());
            "+OK\r\n".to_string()
        }

        "GET" => {
            if args.len() < 2 {
                return "-ERR wrong number of arguments for GET\r\n".to_string();
            }
            match store.get(&args[1]) {
                Some(val) => format!("${}\r\n{}\r\n", val.len(), val),
                None => "$-1\r\n".to_string(), // RESP null bulk string
            }
        }

        "DEL" => {
            if args.len() < 2 {
                return "-ERR wrong number of arguments for DEL\r\n".to_string();
            }
            let deleted = store.del(&args[1]);
            // Returns integer 1 if deleted, 0 if key didn't exist
            format!(":{}\r\n", if deleted { 1 } else { 0 })
        }

        _ => format!("-ERR unknown command '{}'\r\n", args[0]),
    }
}


