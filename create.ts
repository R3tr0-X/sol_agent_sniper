import {
    CREATE_CPMM_POOL_FEE_ACC,
    CREATE_CPMM_POOL_PROGRAM,
    DEVNET_PROGRAM_ID,
    getCpmmPdaAmmConfigId,
    makeSwapCpmmBaseInInstruction,
  } from "@raydium-io/raydium-sdk-v2";
  import {
    createSyncNativeInstruction,
    getOrCreateAssociatedTokenAccount,
    TOKEN_PROGRAM_ID,
  } from "@solana/spl-token";
  import {
    Keypair,
    LAMPORTS_PER_SOL,
    PublicKey,
    SystemProgram,
    Transaction,
  } from "@solana/web3.js";
  import BN from "bn.js";
  import bs58 from "bs58";
  import fs from "fs";
  import path from "path";
  import { connection, initSdk, owner, txVersion } from "../config";
  import {
    decimals,
    JITO_TIP_SOL,
    mintTokens,
    solAmount,
    swapWallets,
    tokenPercentToAddInPool,
  } from "../constants/constants";
  
  export const createPool = async () => {
    const MAX_RETRIES = 5;
    let retries = 0;
    let success = false;
  
    while (retries < MAX_RETRIES && !success) {
      try {
        console.log(`Attempt ${retries + 1} of ${MAX_RETRIES} to create pool...`);
  
        // **Check token info file existence**
        const tokenInfoPath = path.join(__dirname, "../../tokenInfo.json");
        if (!fs.existsSync(tokenInfoPath)) {
          throw new Error(
            "tokenInfo.json not found. Please create a token first."
          );
        }
  
        const tokenInfo = JSON.parse(fs.readFileSync(tokenInfoPath, "utf-8"));
        const raydium = await initSdk({ loadToken: true });
  
        // **Fetch token information**
        // Custom token (mintA)
        const mintA = await raydium.token.getTokenInfo(tokenInfo.address);
        // WSOL (mintB)
        const mintB = await raydium.token.getTokenInfo(
          "So11111111111111111111111111111111111111112"
        );
  
        // **Fetch and adjust fee configurations for devnet**
        const feeConfigs = await raydium.api.getCpmmConfigs();
        if (raydium.cluster === "devnet") {
          feeConfigs.forEach((config) => {
            config.id = getCpmmPdaAmmConfigId(
              DEVNET_PROGRAM_ID.CREATE_CPMM_POOL_PROGRAM,
              config.index
            ).publicKey.toBase58();
          });
        }
  
        let encodedSignedTxns = [];
  
        // **Create the CPMM pool**
        const { extInfo, transaction } = await raydium.cpmm.createPool({
          programId: CREATE_CPMM_POOL_PROGRAM,
          poolFeeAccount: CREATE_CPMM_POOL_FEE_ACC,
          mintA,
          mintB,
          mintAAmount: new BN(
            ((mintTokens * tokenPercentToAddInPool) / 100) * 10 ** decimals
          ),
          mintBAmount: new BN(solAmount * LAMPORTS_PER_SOL),
          startTime: new BN(0),
          feeConfig: feeConfigs[0],
          associatedOnly: false,
          ownerInfo: { useSOLBalance: true },
          txVersion,
        });
  
        if (!extInfo.address.poolId) {
          throw new Error("Failed to get poolId or transaction ID");
        }
  
        encodedSignedTxns.push(bs58.encode(transaction.serialize()));
  
        // **Perform swaps with multiple wallets**
        await Promise.all(
          swapWallets.map(async (wallet) => {
            if (!wallet.privateKey || !wallet.amount) return;
  
            const keypair = Keypair.fromSecretKey(bs58.decode(wallet.privateKey));
  
            // **Get or create associated token accounts with retries**
            let userInputAccount;
            let userOutputAccount;
            while (true) {
              try {
                userInputAccount = await getOrCreateAssociatedTokenAccount(
                  connection,
                  keypair,
                  new PublicKey(mintB.address),
                  keypair.publicKey,
                  false,
                  "finalized",
                  { commitment: "finalized" },
                  new PublicKey(mintB.programId)
                );
                userOutputAccount = await getOrCreateAssociatedTokenAccount(
                  connection,
                  keypair,
                  new PublicKey(mintA.address),
                  keypair.publicKey,
                  false,
                  "finalized",
                  { commitment: "finalized" },
                  new PublicKey(mintA.programId)
                );
                break;
              } catch (e) {
                console.error(
                  `Failed to create ATA for wallet ${keypair.publicKey.toBase58()}`,
                  e
                );
                await new Promise((resolve) => setTimeout(resolve, 1000)); // Wait 1 second
              }
            }
  
            const fundAmount = new BN(wallet.amount * LAMPORTS_PER_SOL);
  
            // Instruction to transfer SOL to the WSOL ATA
            const transferIx = SystemProgram.transfer({
              fromPubkey: keypair.publicKey,
              toPubkey: userInputAccount.address,
              lamports: fundAmount.toNumber(),
            });
  
            // Optional: Sync the WSOL ATA to ensure the token balance reflects the SOL
            const syncIx = createSyncNativeInstruction(
              userInputAccount.address,
              TOKEN_PROGRAM_ID
            );
  
            // **Build swap instruction**
            const swapTxn = makeSwapCpmmBaseInInstruction(
              CREATE_CPMM_POOL_PROGRAM,
              keypair.publicKey, // User public key
              extInfo.address.authority, // Fee account
              extInfo.address.configId,
              extInfo.address.poolId,
              userInputAccount.address,
              userOutputAccount.address,
              extInfo.address.vaultA,
              extInfo.address.vaultB,
              new PublicKey(mintB.programId),
              new PublicKey(mintA.programId),
              new PublicKey(mintB.address), // Pool's mintB
              new PublicKey(mintA.address), // Pool's mintA
              extInfo.address.observationId,
              new BN(wallet.amount * LAMPORTS_PER_SOL),
              new BN(0) // Minimum amount out
            );
  
            // **Create and send transaction**
            const txn = new Transaction().add(transferIx, syncIx, swapTxn);
            txn.feePayer = keypair.publicKey;
            txn.recentBlockhash = (
              await connection.getLatestBlockhash()
            ).blockhash;
            txn.sign(keypair);
  
            const simulationResult = await connection.simulateTransaction(txn);
            console.log("Simulation Result:", simulationResult);
  
            const serializedSwapTxn = txn.serialize();
            let encodedSwapTxn = bs58.encode(serializedSwapTxn);
            encodedSignedTxns.push(encodedSwapTxn);
          })
        );
  
        const jitoTipTx = new Transaction().add(
          SystemProgram.transfer({
            fromPubkey: owner.publicKey,
            toPubkey: new PublicKey(
              "96gYZGLnJYVFmbjzopPSU6QiEV5fGqZNyN9nmNhvrZU5"
            ),
            lamports: JITO_TIP_SOL * LAMPORTS_PER_SOL,
          })
        );
        jitoTipTx.recentBlockhash = (
          await connection.getLatestBlockhash()
        ).blockhash;
        jitoTipTx.feePayer = owner.publicKey;
        jitoTipTx.sign(owner);
  
        const serializedJitoTipTxn = jitoTipTx.serialize();
        let encodedJitoTipTxn = bs58.encode(serializedJitoTipTxn);
        encodedSignedTxns.push(encodedJitoTipTxn);
  
        try {
          const jitoResponse = await fetch(
            `https://mainnet.block-engine.jito.wtf/api/v1/bundles`,
            {
              method: "POST",
              headers: {
                "Content-Type": "application/json",
              },
              body: JSON.stringify({
                jsonrpc: "2.0",
                id: 1,
                method: "sendBundle",
                params: [encodedSignedTxns],
              }),
            }
          );
          if (!jitoResponse.ok) {
            const errorText = await jitoResponse.text();
            throw new Error(`Jito bundle failed: ${errorText}`);
          }
          const jitoResult = await jitoResponse.json();
          console.log(jitoResult);
          const bundleHash = jitoResult.result;
          console.log(`Bundle hash: ${bundleHash}`);
  
          await new Promise((resolve) => setTimeout(resolve, 10000));
          while (true) {
            const bundleStatusResponse = await fetch(
              "https://mainnet.block-engine.jito.wtf/api/v1/getInflightBundleStatuses",
              {
                method: "POST",
                headers: {
                  "Content-Type": "application/json",
                },
                body: JSON.stringify({
                  jsonrpc: "2.0",
                  id: 1,
                  method: "getInflightBundleStatuses",
                  params: [[bundleHash]],
                }),
              }
            );
            const bundleStatusResult = await bundleStatusResponse.json();
            const res = bundleStatusResult.result.value;
            console.log(res);
  
            if (res[0].status === "Failed") {
              throw new Error("Bundle failed");
            } else if (res[0].landed_slot) {
              break;
            }
            await new Promise((resolve) => setTimeout(resolve, 2000));
          }
        } catch (e) {
          throw new Error(`Error sending bundle: ${e}`);
        }
  
        // **Save pool info**
        const poolInfo = { poolId: extInfo.address.poolId.toString() };
        const poolInfoPath = path.join(__dirname, "../../poolInfo.json");
        fs.writeFileSync(poolInfoPath, JSON.stringify(poolInfo, null, 2));
        success = true;
        console.log("Pool creation and swaps completed successfully!");
      } catch (error) {
        retries++;
        console.error(`Attempt ${retries} failed with error:`, error);
        if (retries < MAX_RETRIES) {
          await new Promise((resolve) => setTimeout(resolve, 2000)); // Wait 2 seconds
        } else {
          console.error(`Failed to create pool after ${MAX_RETRIES} attempts.`);
        }
      }
    }
  };