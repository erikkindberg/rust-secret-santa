use rand::rng;
use rand::prelude::SliceRandom;
use mail_send::{SmtpClientBuilder, mail_builder::{MessageBuilder}};
use std::env;
use std::fs;
use dotenv::dotenv;

async fn send_mail(participant: (String, String), recipient: String) -> Result<(), Box<dyn std::error::Error>> {

    let body = format!("Du ska ge en julklapp till {}", recipient);

    let smtp_email = env::var("SMTP_EMAIL").expect("SMTP_EMAIL not set");
    let smtp_password = env::var("SMTP_PASSWORD").expect("SMTP_PASSWORD not set");
    let smtp_hostname = env::var("SMTP_HOSTNAME").expect("SMTP_HOSTNAME not set");
    let smtp_port = env::var("SMTP_PORT")
        .expect("SMTP_PORT not set")
        .parse::<u16>()
        .expect("SMTP_PORT must ve a valid number");

    let message = MessageBuilder::new()
        .from(("Tomten", smtp_email.as_str()))
        .to((participant.0, participant.1))
        .subject("Din secret santa")
        .text_body(body);

    SmtpClientBuilder::new(smtp_hostname.as_str(), smtp_port)
        .implicit_tls(false)
        .credentials((smtp_email.as_str(), smtp_password.as_str()))
        .connect()
        .await?
        .send(message)
        .await?;

    Ok(())

}

fn read_participants(filename: &str) -> Result<Vec<(String, String)>, Box<dyn std::error::Error>> {
    let contents = fs::read_to_string(filename)?;
    let participants: Vec<(String, String)> = contents
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let parts: Vec<&str> = line.split(',').collect();
            (parts[0].trim().to_string(),parts[1].trim().to_string())
        })
        .collect();

    Ok(participants)
}

#[tokio::main]
async fn main() {
    dotenv().ok();
    println!("----------STARTING----------");
    
    let participants = match read_participants("participants.csv") {
        Ok(p) => p,
        Err(e) => {
            println!("Failed to read participants: {}", e);
            return;
        }
    };

    let mut rng = rng();

    let mut shuffled_participants =  participants;
    shuffled_participants.shuffle(&mut rng);

    for (i, participant) in shuffled_participants.iter().enumerate() {
        let mut recipient = i + 1;

        if recipient == shuffled_participants.len() {
            recipient = 0;
        }

        let recipient_name = shuffled_participants[recipient].0.clone();

        if let Err(e) = send_mail(participant.clone(), recipient_name).await {
            println!("✗ Failed to send email to {}: {}", participant.0, e);
        }

    }

    println!("----------FINISHED----------");

}
