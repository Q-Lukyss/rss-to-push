use std::{thread::sleep, time::Duration};

// Scrap a intervel regulier
// scrap n prend un screen du flux a un instant t
// n + 1 et suivants regarde s'il y a une nouvelle entrée
// si nouvelle entrée on scrap l'element
// on le parse dans notification adapter et on l'envoie sur ntfy
use feed_rs::{model::{Entry, Feed}, parser};
use reqwest;
use std::env;
use dotenvy::dotenv;

fn main() {
    dotenv().ok();
    let url : String = env::var("URL").expect("URL doit etre défini dans .env");
    let mut count: u16 = 0;
    let mut feed = get_rss_feed(URL);
    let mut last_news_id = set_latest_news_id(&feed);

    loop {
        feed = get_rss_feed(URL);
        let news = get_latest_news(&feed, &last_news_id); 
        if !news.is_empty() {
            last_news_id = set_latest_news_id(&feed);
        }
        send_news_to_mobile(news);
        sleep(Duration::from_secs(60));
        count += 1;
        println!("Itération : {count}")
    }
}

fn get_rss_feed(url: &str) -> Feed {
    let response = reqwest::blocking::get(url).expect("Erreur dans la requette get sur l'url : {url}");
    let content = response.bytes().expect("Erreur parsing response as bytes");

    let feed = parser::parse(content.as_ref()).expect("Erreur dans la récupération du feed");

    feed
}

fn get_latest_news(feed : &Feed, last_news_id : &String) -> Vec<Entry>{
    let index  = feed.entries.iter().position(|x| x.id == *last_news_id).expect("il devrait y avoir une Entry avec cette Id");
    
    feed.entries
        .iter()
        .enumerate()
        .filter(|(i, _)| *i < index)
        .map(|(_, entry)| entry.clone()) 
        .collect()
}

fn set_latest_news_id(feed : &Feed) -> String {
    let last_news_id : String = feed.entries[0].id.clone();
    last_news_id
}

fn send_news_to_mobile(news : Vec<Entry>){
    println!("News {news:#?}")
}

fn ntfy_adapter(){
    todo!()
}