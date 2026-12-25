# Security

This program has not been audited.

## Report a problem

Please do not open a public issue for a vulnerability. Use "Report a vulnerability" in the
"Security" tab of this repository.

## What it does not protect from

- Snipers can use many wallets. The anti-sniper fee only makes the first two slots expensive: a bot that
  waits for the third pays the normal fee.
- The token cannot be bought in the transaction that creates it, but a purchase can come right after it.
  It pays the anti-sniper fee.
- A purchase by the team from an undisclosed wallet cannot be detected.
- Meteora takes 0.2% of the liquidity at migration. The rest is locked.
- Meteora can upgrade its own programs, which hold the live pools.
- Anyone can create a pool with our Meteora config. Only the launch record tells which tokens are ours.
- The metadata hash reveals a change of the file, it does not prevent it.
- Up to 1,000 tokens (0.001%) of rounding stay locked on the launch authority PDA.
- The price can go to zero.

## If a key is stolen

| Role | Consequence |
| - | - |
| Operator | Can announce and open launches, only ones that respect the rules |
| Admin | Can redirect the fees of future launches and replace the operator |
| Upgrade authority | Can change the rules of future launches, rewrite our launch list and release the rounding tokens above. Cannot create or freeze tokens, unlock liquidity or raise the fees of live tokens |
