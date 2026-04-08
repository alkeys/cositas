use serde::Deserialize;
use serde_json::value::Index;
use core::str;
use std::collections::BTreeMap;
use std::{fs, usize};



#[derive(Deserialize, Debug)]
struct results{
    results: Vec<usuario>,
}

#[derive(Deserialize, Debug)]
struct usuario {
    name: name,
    location: location,
    picture: picture,
}

#[derive(Deserialize, Debug)]
struct name {
    first: String,
    last: String,
}

#[derive(Deserialize, Debug)]
struct location {
    city: String,
    country: String,
}

#[derive(Deserialize, Debug)]
struct picture {
    large: String,
    medium: String,
    thumbnail: String,
}


fn main() {
    //para leer el json desde local es una variable de tipo string sin procesar
    let data = fs::read_to_string("data.json").expect("No se pudo leer el archivo");
    let data: results = serde_json::from_str(&data).expect("No se pudo parsear el JSON");
    let mut maptree_data: BTreeMap<i32, usuario> = data.results
    .into_iter()
    .enumerate()
    .map(|(index, usuario)| (index as i32, usuario))
    .collect();

    println!("{:#?}", maptree_data.get(&1050));

}
