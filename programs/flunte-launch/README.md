# flunte-launch

Solana program behind every Flunte token launch. It sits on top of
[Meteora Dynamic Bonding Curve](https://docs.meteora.ag) (DBC), refuses any launch that breaks the
rules below, and keeps a public record of each launch.

**Not audited.** Built with Anchor 1.2.2.

| Network | Program |
| - | - |
| Devnet | [`3wezAmPr9xneUWBS5fJ9eEeTtCheyzvD4v7oN5jiLTrb`](https://explorer.solana.com/address/3wezAmPr9xneUWBS5fJ9eEeTtCheyzvD4v7oN5jiLTrb?cluster=devnet) |
| Mainnet | Not deployed |

## Rules enforced on-chain

- Fixed supply of 100,000,000 tokens, all of it in the pool at opening: no team allocation, no vesting.
- Mint and freeze authorities revoked, immutable metadata.
- 0.9% trading fee on the curve and after migration, paid in SOL. No other fee.
- Anti-sniper fee: 75% at most, during the slot of the opening and the next one (about 400 ms), then
  0.9% at once. It applies to buys and sells.
- After migration to Meteora DAMM v2, 100% of the liquidity is locked for good.
- Every setting is published at least 5 minutes before the opening.
- The token cannot be bought in the transaction that creates it.

## How a launch works

1. `announce_launch` checks the Meteora config and publishes the name, settings, future token address,
   metadata hash and opening time. The token does not exist yet.
2. `open_launch` creates the token and its pool through Meteora, then reads both back. If anything is
   wrong, the whole transaction is reverted.

`cancel_launch` gives up on a launch before its opening. No instruction can act on a live token.

| Role | Can do |
| - | - |
| Upgrade authority | Upgrade the program, `initialize_platform` once |
| Admin | `set_operator`, `set_fee_claimer` (future launches only), `propose_admin` |
| Operator | `announce_launch`, `open_launch`, `cancel_launch` |

## Build

Needs Rust, Solana 4.1.2 and Anchor 1.2.2. From the root of the repository:

```
anchor build
```

The program address is set in `declare_id!`. To deploy your own copy, run `anchor keys sync` first.

| Path | Content |
| - | - |
| `programs/flunte-launch/src/policy.rs` | Checks of the Meteora config |
| `programs/flunte-launch/src/instructions` | One file per step |
| `programs/flunte-launch/src/constants.rs` | Limits and Meteora constants |
| `idls/flunte_launch.json` | Interface of this program |
| `idls/dynamic_bonding_curve.json` | Interface of Meteora DBC, needed to build |

## Security

See [SECURITY.md](../../SECURITY.md) for the known limits and how to report a problem.

## License

[MIT](../../LICENSE). The Flunte name and logo are not covered by the license.
