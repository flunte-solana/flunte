<p align="center">
  <img src="flunte-logo.png" alt="Flunte" width="640">
</p>

# Flunte

Safer memecoin launches on Solana, with protections anyone can verify on-chain.

**Status: work in progress.** Our launch program is written, open-source and tested on Solana's test network (devnet). It has not been audited yet, and no token has been launched on mainnet yet. This repository holds our safeguards and the launch code, and will hold the launch reports.

## Our mission

Make the memecoin industry far more legitimate and credible than it is today, and give it a better image.

In concrete terms: **drastically reduce the risk of scams and rugpulls.** We want to build, step by step, an environment where memecoin traders can trade with as much peace of mind as possible. Speculation is still risky, and no tool can remove that.

## Why

Memecoin trading on Solana is chaotic. Traders often cannot tell in advance whether a token has hidden mint or freeze authority, supply held by the developer, liquidity that can be withdrawn, or a structure built for insiders. Many launches also die with no activity.

## Phase 1: our own tokens

Phase 1 is the beginning of the environment we want to build for memecoin traders.

We start by launching our own tokens, so that memecoin traders can already trade in good conditions: a drastically lower risk of rugpulls and scams, and a community and visibility behind each launch so that tokens do not die unnoticed. Every launch has the same protections, checked by our on-chain program before the token exists. There can be one or several per day, depending on how active the community is and on time zones (Asia, Europe, the Americas). A recurring series concentrates activity instead of spreading it over thousands of dead tokens.

Phase 1 lets us:

- test the concept with real users;
- build the first community;
- learn what we need to build our own launchpad;
- help fund that launchpad from trading fees.

## Built-in protections

A written rule can be broken. So whenever we can, we make the risk technically impossible instead.

Usually, a token is created first and traders have to work out afterwards whether it is safe. With Flunte, the rules are checked **before the token exists**: if a launch breaks one of them, our on-chain program refuses to create the token. This also applies to us.

**Locked on-chain**

| Risk for traders | What our program enforces |
| - | - |
| The team creates more tokens | Fixed supply of 100,000,000 tokens. Mint authority revoked: no new tokens can ever be created |
| Your wallet gets frozen | Freeze authority revoked: nobody can freeze your tokens |
| The team pulls the liquidity | Once the launch curve is complete, the liquidity moves to a trading pool and is locked forever. Nobody can withdraw it, including us |
| The team gives itself tokens | 0% allocation: the whole supply goes to the market |
| Hidden fee or tax | A 0.9% trading fee, before and after the curve is complete. No other Flunte fee, no token tax |
| Bots buy everything at the opening | A temporary anti-sniper fee of up to 75% during the first two blocks (about 0.4 seconds), then 0.9% at once |
| Insiders buy inside the launch transaction | Refused: nobody can buy in the transaction that creates the token |
| Settings changed at the last minute | All settings are published on-chain at least 5 minutes before trading starts and cannot be edited |
| The token is renamed later | Name, symbol and metadata link are permanent |
| Fake Flunte tokens | A public on-chain list of every launch, including cancelled ones |

The anti-sniper fee makes instant sniping very expensive, not impossible: a bot that waits for the third block pays 0.9% like everyone.

The curve and the pool run on [Meteora](https://docs.meteora.ag), which keeps 20% of the trading fees. Flunte receives the other 0.72%, in SOL and never in tokens, so we have no tokens to sell to our community.

**Our public commitments, which anyone can check**

- 0% of the supply held by developer or company wallets. We publish these wallets.
- A launch card before trading starts: wallets involved, authority status, settings and how to verify them.
- A follow-up report 1 hour and 24 hours after launch, including holder concentration. Failures are disclosed.
- No promises of returns, no fake urgency, and paid partnerships labelled as paid.

## Phase 2: our own launchpad

Once we have enough budget, we will build our own launchpad and trading terminal to compete with the largest platforms, such as pump.fun, while making everything as safe as we can.

- **AI detection:** it analyses the tokens created on our launchpad (snipers, past transactions of the wallets involved, recurring patterns) and marks suspicious coins as suspect. The goal is to make rugpulls far harder and more expensive.
- **ID-verified badge:** creators can choose to go through KYC and get a badge, as an extra layer of safety.
- **More protections:** we will keep looking for stronger anti-scam measures when Phase 2 starts.

The AI, the launchpad and the terminal are not built yet. No system, badge included, can guarantee that a token is safe.

## What we do not promise

Trading memecoins is speculative and you can lose all your capital. These protections remove avoidable risks. They do not stop other wallets from selling, and they do not guarantee any price.

The known limits of our program are listed in [SECURITY.md](SECURITY.md).

## License

The launch code and these safeguards are released under an open-source license ([MIT](LICENSE)). The Flunte name and logo are not covered by that license.
