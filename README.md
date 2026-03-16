Follow-along repo done with https://solana.com/docs/programs/rust/program-structure

## Run the instruction
To run the example create `.env` file using `.env.example`, or specify variables manually:

```sh
PROGRAM_ID=<deployed-program-address>
RPC_URL=<rpc-url>
```

Then run client example:
```sh
cargo run --example client
```