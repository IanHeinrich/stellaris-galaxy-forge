# Report server

This server takes the bug reports that players send from inside
Stellaris Galaxy Forge. Nobody needs an account. It keeps each report in a
folder on its disk and opens an issue for it in a private GitHub repository.

It is a workspace of its own, so the app's build and dependencies don't
include it.

## How a report arrives

1. The app asks for a ticket: `POST /v1/tickets`. A ticket is good for one
   report and 30 minutes. The answer says how many bytes of files the server
   can take now.
2. The app sends the text: `POST /v1/report`. The answer is the report's
   number, like `GF-ACDEFG`.
3. The app sends each file: `PUT /v1/report/files/<kind>`. The kinds are
   `log`, `previous-log`, `document`, `backup` and `game-log`.
4. The app says it has finished: `POST /v1/report/done`. The server then
   opens the issue. If this never comes, it opens the issue when the ticket
   expires.

A failed request gets `{"error": "<code>"}`. `src/refusal.rs` lists the codes.

Each report has a folder named by date and number. It holds `report.json`,
the files, and `issue.json` once the server has tried to open the issue. The
issue has the player's text and the names of the files. The files and the
contact detail stay on the server. This server never writes down the address a
report came from.

## Limits

| What | Default |
|---|---|
| Reports from one connection | 3 an hour, 10 a day |
| Reports from one IPv6 /48 network | 20 a day |
| Tickets for one connection | 20 an hour |
| Files from one connection | 200 MB a day, failed uploads included |
| Requests open at once from one connection | 8 |
| Reports from everyone | 40 an hour, 200 a day |
| Files with one report | 60 MB |
| One log file | 2 MB |
| Files from everyone | 1 GB a day |
| Files held at once | 4 GB |
| Free disk space to leave | 5 GB |
| Time until a report is deleted | 90 days |
| Slowest upload | 512 KB in 30 seconds, about 140 kbit/s |
| Longest upload | 20 minutes for a file |

A connection is an IPv4 address or an IPv6 /48 network, because one home can
have a whole /48. Reports are counted for each /64 in it as well. A day in the
totals for everyone is a UTC day. Text is still taken when a limit on files is
reached.

Every limit is a setting. `.env.example` lists all settings with their
defaults.

## Run it locally

Run these in Git Bash from this folder. `target/` is ignored by git, so the
reports can go there.

```sh
export GITHUB_REPO=someone/private GITHUB_TOKEN=none
export GITHUB_API_URL=http://127.0.0.1:1
export LISTEN=127.0.0.1:8080 DATA_DIR=target/data
export ALLOW_MISSING_CLIENT_IP=true
cargo run
```

Nothing answers at that GitHub address, so reports are stored and no issue is
opened. The log says so at each try.

Run the checks:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The tests start the real server with a stand-in for GitHub and Turnstile. They
need no network.

## Set it up on a host

The server needs Docker with Compose, and Caddy in a container in front of it.

1. Run the `Report server` workflow on GitHub to build the image. It is pushed
   to `ghcr.io` as `latest` and under the commit it was built from. A new
   package on `ghcr.io` is private. Make it public, or sign in on the host with
   `docker login ghcr.io`.
2. Make the network that Caddy and this server share, and add it to Caddy's
   Compose file as an external network:

   ```sh
   docker network create edge
   ```

3. Make the folder for the reports. The server runs as user 65532, and your own
   group can read it:

   ```sh
   sudo install -d -o 65532 -g "$(id -gn)" -m 750 /srv/data/forge-reports
   ```

4. Copy `compose.yaml` and `.env.example` to `/opt/forge-reports` and rename
   the second to `.env`. Only you should be able to read it:

   ```sh
   chmod 600 .env
   ```

5. Fill in `GITHUB_REPO` and `GITHUB_TOKEN`. Use a fine-grained token for that
   one repository with Issues set to read and write.

   The token expires on the date you give it, so put that date in your
   calendar. After it, no more issues appear and `docker compose logs` shows
   `GitHub answered 401 Unauthorized`. From an hour on it also shows a line
   that starts with `issues are stuck`, once an hour. No report is lost. Put a
   new token in `.env` and run `docker compose up -d`, and the missing issues
   are opened.
6. Add this to the Caddyfile, with your own host name. The first block is
   Caddy's global options. There can be only one, at the top of the file, so if
   you have it already, add the `log default` part to it.

   ```
   {
       log default {
           exclude http.log.error.forge_reports
       }
   }

   reports.example.com {
       log forge_reports {
           output discard
       }
       request_body {
           max_size 70MB
       }
       reverse_proxy forge-reports:8080 {
           header_up X-Client-IP {remote_host}
       }
   }
   ```

   `header_up` replaces whatever the client sent, and the limits for each
   connection depend on that.

   The two `log` parts keep players' addresses and tickets out of Caddy's logs.
   Caddy writes both when it can't reach this server, even with access logs
   off. One rare line can still get through: when an answer is cut off half-way,
   Caddy logs a warning with the address. The other sites in the Caddyfile keep
   their logs. Don't use `handle_errors` for this, because it also hides the
   errors of the other sites. If you have other logs in the global options that
   take everything, add the same `exclude` line to them.
7. Start it, and check that it answers:

   ```sh
   docker compose up -d
   docker compose logs
   curl https://reports.example.com/health
   ```

To update, run the workflow again and then `docker compose pull` and
`docker compose up -d`. To go back to an older version, set `FORGE_REPORTS_TAG`
in `.env` to its commit.

A restart forgets the open tickets, the counts for each connection and the
count for the last hour. A player who is sending a report at that moment has
to send it again. The daily totals for everyone are read from the folders, and
missing issues are opened.

## Look at a report

The issue names the folder. Copy it to your own computer:

```sh
scp -r <host>:/srv/data/forge-reports/<folder> .
```

Anyone can send a report, so don't trust what is in it. Open a save only with
Galaxy Forge or `sgf`.

## Delete a report

A player can ask for this with the report's number.

```sh
ssh -t <host> sudo rm -r /srv/data/forge-reports/<folder>
```

Then delete the issue on GitHub. The server counts the freed space at its next
restart.

When the files take up 80% of the space for them, the log shows a line that
starts with `files are filling up`, once an hour. When the space is full, the
server takes text and no files. Delete folders you no longer need, then run
`docker compose restart`.

## Turn on the robot check

With the check on, the app opens a page of this server in the player's browser
before it can send a report. The page has a Cloudflare Turnstile widget.

The sign that you need it is a daily total that keeps filling up: junk reports
arrive day after day, and players are told that the server takes no more today.

1. Make a widget in Cloudflare's dashboard and add this server's host name to
   it.
2. In `.env`, set `PUBLIC_URL`, `TURNSTILE_SITE_KEY` and `TURNSTILE_SECRET`,
   and set `ROBOT_CHECK=true`.
3. Run `docker compose up -d`.

## Close it

Set `ACCEPT_REPORTS=false` in `.env` and run `docker compose up -d`. The app
then tells players that reports are closed. Missing issues are still opened and
old reports are still deleted.

`docker compose down` stops the server altogether.
