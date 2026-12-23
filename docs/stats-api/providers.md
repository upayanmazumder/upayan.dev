# Providers
[Docs](../README.md) / [Stats API](../stats-api.md) / Providers

## Spotify credentials

Create an app in the [Spotify dashboard](https://developer.spotify.com/dashboard). Authorize your own account with the [authorization code flow](https://developer.spotify.com/documentation/web-api/tutorials/code-flow). Request `user-read-currently-playing user-read-playback-state user-read-recently-played user-top-read` scopes. Exchange the authorization code for a refresh token. Set `SPOTIFY_CLIENT_ID`, `SPOTIFY_CLIENT_SECRET`, and `SPOTIFY_REFRESH_TOKEN`. Keep the token and secret server-side. Spotify can limit access to approved users in development mode. Reauthorize when scopes change.

## Discord presence

Set `DISCORD_USER_ID` to your Discord user ID. Join the [Lanyard server](https://github.com/Phineas/lanyard#readme) with that account. Lanyard must monitor the account. Invisible presence can appear offline. Spotify data in Discord depends on account linking and presence settings. The Spotify Web API and Lanyard Spotify views can differ. The existing bot credentials in `.env` are not required by this service.

## GitHub contributions

Create a GitHub classic token with the `read:user` scope. Set `GITHUB_TOKEN` to that token. Set `GITHUB_USER` only if the login differs from `upayanmazumder`. The service queries the GraphQL `contributionsCollection` for the last year.

Private contributions count only when the profile setting allows them. On GitHub, open your profile, select **Contribution settings**, and enable **Private contributions**. The counts then include private work. The response contains dates, counts, and levels only. It never contains repository names.

The service caches a successful calendar for 6 hours. Concurrent requests share one upstream call. A failed request is cached for 60 seconds so that a GitHub outage does not cause repeated calls.

`GET /api/github/contributions` returns:

```json
{"user":"upayanmazumder","total":1234,"weeks":[{"days":[{"date":"2025-10-12","count":3,"level":2}]}],"fetched_at":"2026-10-13T10:00:00Z"}
```

`weeks` is oldest first. Each week runs Sunday to Saturday. The first and last week can be partial. `level` is 0 to 4 and follows GitHub's quartiles. `fetched_at` is the UTC time of the upstream request. Without `GITHUB_TOKEN` the route returns 503 with `{"error":"github contributions not configured"}`. A GitHub request failure or a GraphQL error returns 502 with a fixed error message.

## Provider access problems

If Spotify token refresh returns HTTP 400, check the client ID, client secret, and refresh token as one credential set. Reauthorize the account with all four scopes after a credential or scope change. A configured token alone does not prove that Spotify will accept it.

If Lanyard returns HTTP 404 for the Discord user ID, check the ID and join the Lanyard server with that account. A bot token does not register a user with Lanyard. This service uses Lanyard for presence. It does not connect a Discord bot to the gateway.

Sources: [Spotify currently playing](https://developer.spotify.com/documentation/web-api/reference/get-the-users-currently-playing-track), [recent tracks](https://developer.spotify.com/documentation/web-api/reference/get-recently-played), [top items](https://developer.spotify.com/documentation/web-api/reference/get-users-top-artists-and-tracks), [Lanyard REST](https://github.com/Phineas/lanyard#api-docs), [GitHub contributions collection](https://docs.github.com/en/graphql/reference/objects#contributionscollection).
