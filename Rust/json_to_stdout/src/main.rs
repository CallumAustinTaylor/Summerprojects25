use std::{process::exit, fs::read_to_string, env}; 
use serde::Deserialize;
use serenity::{prelude::*, model::channel::Message, async_trait, model::gateway::Ready };
use tokio;



#[derive(Deserialize)]
struct Tunnel {
    public_url: String
}
#[derive(Deserialize)]
struct Response {
    tunnels: Vec<Tunnel>,
}

struct Handler;

#[async_trait]
impl EventHandler for Handler {
    async fn message(&self, ctx: Context, msg: Message) {
        if msg.content == "!ping" {
            if let Err(why) = msg.channel_id.say(&ctx.http, "").await {
                println!("Error sending message: {why:?}");
            }
        }
    }
}

#[tokio::main]
async fn deserialise_json() -> Result<(), Box<dyn std::error::Error>> {
    
    let token = env::var("DISCORD_TOKEN").expect("Expected a token in the environment");
    
    let mut client = Client::builder(&token).event_handler(Handler).await.expect("Err creating client");
    
    let read_json = tokio::task::spawn_blocking(|| -> String {
        let serialised = read_to_string("/home/callum/Documents/MinecraftServer/1.21.8v/temp/temp.json");
        serialised.expect("Expected a written json. Whoopsie!!")
    });

    let serialised:String = read_json.await.unwrap();

    let response: Response = serde_json::from_str(&serialised)?;


    // response contains my data. It has a field called tunnels. tunnels is a Vec of Tunnel. So
    // each pulbic_url field incraments the index as each index holds the data of the public_url.
    match response.tunnels.len() {
       0 => {
           println!("There was an error and no TCP address was found.");
           exit(1);
       }, 
       1 => {
           println!("{}",response.tunnels[0].public_url);
       },
       _ => {
           println!("The number of TCP addresses was greater than 1. Restarting...");
           exit(1);
       }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>>{
    deserialise_json()
}
