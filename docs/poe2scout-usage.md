# poe2scout usage

poe2scout limits its API to 60 requests per minute per IP address, in a sliding window, without a queue ([source](https://github.com/poe2scout/poe2scout/blob/main/net/Poe2scout.Api/Ioc/ServiceCollectionExtensions.cs)). The limit applies to each player's machine, not to the application as a whole. A full refresh is about 26 requests (the list of the categories, the rates of the currencies, then the 24 categories of 2026-10-25, 250 items per page), once an hour; copying an item makes no request. The application still follows these rules:

- Space the requests of a refresh: one per second at most (1.1 seconds in the code, so that the refreshes of several leagues in a row never fit 61 requests in a minute).
- When the API refuses a request, wait and retry at the next attempt, without insisting: a refresh stops at its first failed request. Without an answer (no network), the next attempt comes a minute later, with one request. When the API answers with an error, or with something the application can't read (after a change of the game, say), or leaves a request without answer after the first ones of the refresh, the same refresh would fail the same way after as many requests: the next attempt waits 1, 2, 4… minutes, an hour at most (`Backoff` in `src/http.rs`, network review of 2026-11-10).
- Keep the loaded price histories in memory: copying an item again makes no new request.
- Send a `User-Agent` with the application name, its version and the repository address.
- Tell the poe2scout maintainers about the application, on their Discord (linked from [poe2scout.com](https://poe2scout.com)), when the releases reach 100 downloads in total (`gh release view` gives the count of each archive). Done by the owner on 2026-12-13, before the post on Reddit, the releases at 87 downloads: the message names the `User-Agent` of the application, the paths it reads, its pace and its waits, and offers to change whatever they ask; their answer, if one comes, is written here.

After Path of Exile 2 1.0 (step 1.0c1, 2026-12-14): the list of the categories of Conquerors of Wraeclast, read with one request, holds 24 of them still, 7 of uniques (`accessory`, `armour`, `flask`, `jewel`, `map`, `weapon`, `sanctum`) and 17 of currencies (`currency`, `fragments`, `runes`, `essences`, `ultimatum`, `expedition`, `ritual`, `vaultkeys`, `breach`, `abyss`, `uncutgems`, `lineagesupportgems`, `delirium`, `incursion`, `idol`, `verisium`, `vaal`). The application reads them by the ids the list gives, none written in its code but `currency`, downloaded first: its refresh of that night kept 484 uniques and 621 currencies of the league.

## The volume of a currency

Read in the source (`net/Poe2scout.Api`, `net/Poe2scout.CurrencyPriceLog.Worker`, commit `46261715`), then checked with two requests on Conquerors of Wraeclast (step 26a1, 2026-12-28):

- **A quantity counts the units exchanged**, neither the trades nor the offers: the `volume_traded` of the currency exchange of the game, added up over the pairs of the currency. `CurrentQuantity` is that of the last hour read, two hours old at the time of the check: 42 Mirrors of Kalandra, 1,306,663 Divine Orbs.
- **The volume by day costs no request**: `PriceLogs`, in the answers of `Currencies/ByCategory` the application downloads already, holds the average price and the quantity of each of the last 7 days (1,213 Mirrors on 2026-12-27), a `null` for a day without any, which keeps its place. The application keeps both, for the uniques too, whose quantity is that of their offers.
- **These days are those of UTC**, the first one under way: nearly empty just after midnight UTC, so never compared as it is with a whole day.
- **The last 24, 48 or 72 hours** take one request per currency looked at: `Items/{ItemId}/History?logCount=72` (a multiple of 4), an entry per hour with its price and its quantity, 6 KB. The `ItemId` is in the answers by category, not read today.
- **For all the currencies at once**, `frequencyHours` of `Currencies/ByCategory` cuts the time in steps of 1 to 24 hours, but gives 7 or 8 of them, and never beside the days: 17 requests more at each refresh.
- **Two letters find most currencies**: the first two of a word of its name (of three letters at least, articles aside) bring a currency in the first ten rows of the search for 100 in English and 98 in French of the 100 most exchanged, by the units of the last hour at their median price (Conquerors of Wraeclast, 2026-12-29 21:54 UTC).
- **The orb the players pay in**: `Leagues/{league}/SnapshotPairs` gives every pair exchanged in the last hour, one request, 284 KB compressed. The rule of the [Market tab](../specs.md#market) (Divine Orbs from 2, else Chaos Orbs from 1, else Exalted Orbs) agrees with the orb most paid in for 74 % of 611 currencies, the best thresholds found for 75 %: not worth that request at each refresh.

## The offers of a unique

Read in the source (`net/Poe2scout.UniquePriceLog.Worker`, commit `46261715`, 2026-12-29):

- **The quantity of a unique counts the offers on sale**, never the sales: the total its search finds for instant buyout, uncorrupted but for the jewels, when poe2scout reads it. Its price is that of the cheapest.
- **No source of the application gives the sales of a unique, nor of a rare**: they don't go through the currency exchange of the game, whose volumes poe2scout reads, and an offer gone from the trade site may have been sold, withdrawn or priced again. Watching the offers in the background is out of the guardrails of the [trade site](trade-site-usage.md).
