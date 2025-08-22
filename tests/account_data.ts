import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { SmcSolana } from "../target/types/smc_solana";
import {PublicKey} from "@solana/web3.js"; 
import { Keypair } from '@solana/web3.js';

const IDL = require('../target/idl/smc_solana.json');
const PROGRAM_ID = new PublicKey(IDL.address);

describe("account_data", () => {
  // Configure the client to use the local cluster.
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const program = anchor.workspace.smcSolana as Program<SmcSolana>;
  const payer = provider.wallet.publicKey; 

  async function printAccountBalance(account: PublicKey) {
    const balance = await anchor.getProvider().connection.getBalance(account); 

    console.log(`------${balance}-----`)
  }

  it("Create account data", async () => {
      // Generate a new keypair for the addressInfo account
      // Help me get local signer 
      
    printAccountBalance(payer); 
    const addressInfoAccount = new Keypair();
    const addressInfo = {
      name: 'Joe C',
      houseNumber: 136,
      street: 'Mile High Dr.',
      city: 'Solana Beach',
    };

    // Add your test here.
    const tx = await program.methods.createAddressInfo(addressInfo.name, addressInfo.houseNumber, addressInfo.street, addressInfo.city).accounts({
        addressInfo: addressInfoAccount.publicKey, 
        payer: payer
    }).signers([addressInfoAccount])
    .rpc(); 
      // fetch the account using Anchor's generated client
    const account = await program.account.addressInfo.fetch(addressInfoAccount.publicKey);
    console.log("addressInfo (decoded):", account);
    console.log("name:", account.name);
    console.log("houseNumber:", account.houseNumber);
    console.log("street:", account.street);
    console.log("city:", account.city);

    // console.log("Your transaction signature", tx);
  });
});
