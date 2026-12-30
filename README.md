[**AnimeThemes**](https://animethemes.moe/) is a simple and consistent repository of anime opening and ending themes. We provide direct links to high quality WebMs of your favorite OPs and EDs for your listening and discussion needs.

This is the repository for the server application that is responsible for AnimeThemes.moe resource management, API, and other services related to serving the AnimeThemes database.

# Installation

- [Prerequisites](#prerequisites)
- [Setup](#setup)
  - [Running](#running)
  - [Extra Configuration](#extra-configuration)
  - [Users](#users)
  - [Search](#search)
- [Resources](#resources)

## Prerequisites

* [Docker](https://www.docker.com/)

Docker will setup Rust, MySQL, Typesense and Redis for you. If you are on Windows, use the [WSL](https://learn.microsoft.com/windows/wsl/install) terminal.

## Setup

```bash
# Clone the repository
git clone git@github.com:AnimeThemes/animethemes-server-rust.git
cd animethemes-server-rust

# Copy the .env.example to .env and change it for your needs.
cp .env.example .env
```

Open the `/etc/hosts` file and paste the contents there:

```
127.0.0.1 animethemes-rs.test
```

```bash
# Build the shared services used by php and rust servers
docker compose -p animethemes-shared -f docker-compose.shared.yml pull
docker compose -p animethemes-shared -f docker-compose.shared.yml up -d

# Build the main Docker image and start the containers
docker build -t animethemes-server-rs:local .
docker compose up -d

# Generate a new APP_KEY
docker compose exec server-rs animethemes-server-rs key:generate

# Import dumps if you have one
docker exec -i animethemes-shared-mysql mysql -u root animethemes < content.sql

# Run the migrations
docker compose exec server-rs animethemes-server-rs migrate

# Seed the database
docker compose exec server-rs animethemes-server-rs db:seed
```

### Running

* GraphQL: http://animethemes-rs.test/graphql
* GraphiQL: http://animethemes-rs.test

## Extra Configuration

### Users

```sh
# Create a new user
docker compose exec server-rs animethemes-server-rs create:user Name example@example.com Password1.

# Assign a role to the user
docker compose exec server-rs animethemes-server-rs permission:assign-role "Admin" 1
```

### Search

Import models into our indices using:

```sh
docker compose exec server-rs animethemes-server-rs search:import Anime
docker compose exec server-rs animethemes-server-rs search:import Artist
docker compose exec server-rs animethemes-server-rs search:import Entry
docker compose exec server-rs animethemes-server-rs search:import Playlist
docker compose exec server-rs animethemes-server-rs search:import Series
docker compose exec server-rs animethemes-server-rs search:import Song
docker compose exec server-rs animethemes-server-rs search:import Studio
docker compose exec server-rs animethemes-server-rs search:import Theme
docker compose exec server-rs animethemes-server-rs search:import Video
docker compose exec server-rs animethemes-server-rs search:import ThemeGroup
```

### MySQL Terminal

To open the MySQL Terminal:

```bash
docker exec -it animethemes-shared-mysql mysql -u root animethemes
```

# Resources

Please make use of the #api channel in the [**Discord Server**](https://discordapp.com/invite/m9zbVyQ) for questions pertaining to the AnimeThemes database or API.
