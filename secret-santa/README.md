# 🎅 Secret Santa Assignment Generator

A Rust-based Secret Santa assignment tool that randomly pairs participants and automatically sends email notifications to each person with their assigned recipient.

The script works by placing participants in a Vec, shuffling it using rng and assigning everyone to their right neighbour (person in last index is assigned to person in first index).

## Prerequisites

- Rust 1.70+ (install from [rustup.rs](https://rustup.rs))
- SMTP server access (e.g., Gmail with App Password)

## Setup

1. **Clone the repository**
   ```bash
   git clone <repository-url>
   cd secret-santa
   ```

2. **Create a `.env` file** in the project root:
   ```env
   SMTP_EMAIL=your-email@gmail.com
   SMTP_PASSWORD=your-app-password
   SMTP_HOSTNAME=example.mailservice.com
   SMTP_PORT=123
   ```

3. **Create a `participants.csv` file** with your participants:
   ```csv
   Alice, alice@example.com
   Bob, bob@example.com
   Charlie, charlie@example.com
   Diana, diana@example.com
   ```

4. **Install dependencies**
   ```bash
   cargo build
   ```

## Usage

Run the Secret Santa assignment:

```bash
cargo run
```

The program will:
1. Load participants from `participants.csv`
2. Randomly shuffle and assign each person to give a gift to another
3. Send an email to each participant with their assignment
4. Report only if any emails fail to send

## Gmail Setup

If using Gmail:

1. Enable 2-factor authentication on your Google account
2. Generate an App Password:
   - Go to Google Account → Security → 2-Step Verification → App Passwords
   - Create a new app password for "Mail"
3. Use the generated password in your `.env` file

## File Structure

```
secret-santa/
├── Cargo.toml           # Project dependencies
├── .env                 # Environment variables (not committed)
├── participants.csv     # List of participants (not committed)
├── .gitignore          # Git ignore rules
└── src/
    └── main.rs         # Main application code
```

## Security Notes

- Never commit `.env` or `participants.csv` to version control
- Use app-specific passwords, not your main email password
- The `.gitignore` file is configured to exclude sensitive files

## Dependencies

- `rand` - Random number generation for shuffling
- `mail-send` - SMTP email sending
- `tokio` - Async runtime
- `dotenv` - Environment variable management

## License

MIT

## Contributing

Feel free to open issues or submit pull requests for improvements!
