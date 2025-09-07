import { Buffer } from "buffer";
import { Address } from '@stellar/stellar-sdk';
import {
  AssembledTransaction,
  Client as ContractClient,
  ClientOptions as ContractClientOptions,
  MethodOptions,
  Result,
  Spec as ContractSpec,
} from '@stellar/stellar-sdk/contract';
import type {
  u32,
  i32,
  u64,
  i64,
  u128,
  i128,
  u256,
  i256,
  Option,
  Typepoint,
  Duration,
} from '@stellar/stellar-sdk/contract';
export * from '@stellar/stellar-sdk'
export * as contract from '@stellar/stellar-sdk/contract'
export * as rpc from '@stellar/stellar-sdk/rpc'

if (typeof window !== 'undefined') {
  //@ts-ignore Buffer exists
  window.Buffer = window.Buffer || Buffer;
}


export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CBOCGJLXPP3AOARKQ6ODJQUO2VQRUD5LGO7BENAZIAJSJCFCJHCYNDZV",
  }
} as const

export const WagerError = {
  1: {message:"AlreadyInitialized"},
  2: {message:"NotInitialized"},
  3: {message:"Unauthorized"},
  4: {message:"InvalidStake"},
  5: {message:"InvalidOutcome"},
  6: {message:"InvalidEventId"},
  7: {message:"StorageError"},
  8: {message:"Overflow"}
}


export interface WagerPlacedEvent {
  event_id: string;
  farmer: string;
  stake: i128;
}


export interface OutcomeSetEvent {
  event_id: string;
  outcome: i128;
}


export interface YieldAdjustedEvent {
  adjustment: i128;
  farmer: string;
}

export interface Client {
  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  initialize: ({admin, reflector_client, vault_contract}: {admin: string, reflector_client: string, vault_contract: string}, options?: {
    /**
     * The fee to pay for the transaction. Default: BASE_FEE
     */
    fee?: number;

    /**
     * The maximum amount of time to wait for the transaction to complete. Default: DEFAULT_TIMEOUT
     */
    timeoutInSeconds?: number;

    /**
     * Whether to automatically simulate the transaction when constructing the AssembledTransaction. Default: true
     */
    simulate?: boolean;
  }) => Promise<AssembledTransaction<Result<boolean>>>

  /**
   * Construct and simulate a place_wager transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  place_wager: ({farmer, event_id, stake}: {farmer: string, event_id: string, stake: i128}, options?: {
    /**
     * The fee to pay for the transaction. Default: BASE_FEE
     */
    fee?: number;

    /**
     * The maximum amount of time to wait for the transaction to complete. Default: DEFAULT_TIMEOUT
     */
    timeoutInSeconds?: number;

    /**
     * Whether to automatically simulate the transaction when constructing the AssembledTransaction. Default: true
     */
    simulate?: boolean;
  }) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a get_farmer_wagers transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  get_farmer_wagers: ({farmer}: {farmer: string}, options?: {
    /**
     * The fee to pay for the transaction. Default: BASE_FEE
     */
    fee?: number;

    /**
     * The maximum amount of time to wait for the transaction to complete. Default: DEFAULT_TIMEOUT
     */
    timeoutInSeconds?: number;

    /**
     * Whether to automatically simulate the transaction when constructing the AssembledTransaction. Default: true
     */
    simulate?: boolean;
  }) => Promise<AssembledTransaction<Map<string, i128>>>

  /**
   * Construct and simulate a get_yield_adjustments transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  get_yield_adjustments: ({farmer}: {farmer: string}, options?: {
    /**
     * The fee to pay for the transaction. Default: BASE_FEE
     */
    fee?: number;

    /**
     * The maximum amount of time to wait for the transaction to complete. Default: DEFAULT_TIMEOUT
     */
    timeoutInSeconds?: number;

    /**
     * Whether to automatically simulate the transaction when constructing the AssembledTransaction. Default: true
     */
    simulate?: boolean;
  }) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a set_event_outcome transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  set_event_outcome: ({admin, event_id, outcome}: {admin: string, event_id: string, outcome: i128}, options?: {
    /**
     * The fee to pay for the transaction. Default: BASE_FEE
     */
    fee?: number;

    /**
     * The maximum amount of time to wait for the transaction to complete. Default: DEFAULT_TIMEOUT
     */
    timeoutInSeconds?: number;

    /**
     * Whether to automatically simulate the transaction when constructing the AssembledTransaction. Default: true
     */
    simulate?: boolean;
  }) => Promise<AssembledTransaction<Result<boolean>>>

  /**
   * Construct and simulate a ping transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  ping: (options?: {
    /**
     * The fee to pay for the transaction. Default: BASE_FEE
     */
    fee?: number;

    /**
     * The maximum amount of time to wait for the transaction to complete. Default: DEFAULT_TIMEOUT
     */
    timeoutInSeconds?: number;

    /**
     * Whether to automatically simulate the transaction when constructing the AssembledTransaction. Default: true
     */
    simulate?: boolean;
  }) => Promise<AssembledTransaction<string>>

}
export class Client extends ContractClient {
  static async deploy<T = Client>(
    /** Options for initializing a Client as well as for calling a method, with extras specific to deploying. */
    options: MethodOptions &
      Omit<ContractClientOptions, "contractId"> & {
        /** The hash of the Wasm blob, which must already be installed on-chain. */
        wasmHash: Buffer | string;
        /** Salt used to generate the contract's ID. Passed through to {@link Operation.createCustomContract}. Default: random. */
        salt?: Buffer | Uint8Array;
        /** The format used to decode `wasmHash`, if it's provided as a string. */
        format?: "hex" | "base64";
      }
  ): Promise<AssembledTransaction<T>> {
    return ContractClient.deploy(null, options)
  }
  constructor(public readonly options: ContractClientOptions) {
    super(
      new ContractSpec([ "AAAABAAAAAAAAAAAAAAACldhZ2VyRXJyb3IAAAAAAAgAAAAAAAAAEkFscmVhZHlJbml0aWFsaXplZAAAAAAAAQAAAAAAAAAOTm90SW5pdGlhbGl6ZWQAAAAAAAIAAAAAAAAADFVuYXV0aG9yaXplZAAAAAMAAAAAAAAADEludmFsaWRTdGFrZQAAAAQAAAAAAAAADkludmFsaWRPdXRjb21lAAAAAAAFAAAAAAAAAA5JbnZhbGlkRXZlbnRJZAAAAAAABgAAAAAAAAAMU3RvcmFnZUVycm9yAAAABwAAAAAAAAAIT3ZlcmZsb3cAAAAI",
        "AAAAAQAAAAAAAAAAAAAAEFdhZ2VyUGxhY2VkRXZlbnQAAAADAAAAAAAAAAhldmVudF9pZAAAABEAAAAAAAAABmZhcm1lcgAAAAAAEwAAAAAAAAAFc3Rha2UAAAAAAAAL",
        "AAAAAQAAAAAAAAAAAAAAD091dGNvbWVTZXRFdmVudAAAAAACAAAAAAAAAAhldmVudF9pZAAAABEAAAAAAAAAB291dGNvbWUAAAAACw==",
        "AAAAAQAAAAAAAAAAAAAAEllpZWxkQWRqdXN0ZWRFdmVudAAAAAAAAgAAAAAAAAAKYWRqdXN0bWVudAAAAAAACwAAAAAAAAAGZmFybWVyAAAAAAAT",
        "AAAAAAAAAAAAAAAKaW5pdGlhbGl6ZQAAAAAAAwAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAABByZWZsZWN0b3JfY2xpZW50AAAAEwAAAAAAAAAOdmF1bHRfY29udHJhY3QAAAAAABMAAAABAAAD6QAAAAEAAAfQAAAACldhZ2VyRXJyb3IAAA==",
        "AAAAAAAAAAAAAAALcGxhY2Vfd2FnZXIAAAAAAwAAAAAAAAAGZmFybWVyAAAAAAATAAAAAAAAAAhldmVudF9pZAAAABEAAAAAAAAABXN0YWtlAAAAAAAACwAAAAEAAAPpAAAACwAAB9AAAAAKV2FnZXJFcnJvcgAA",
        "AAAAAAAAAAAAAAARZ2V0X2Zhcm1lcl93YWdlcnMAAAAAAAABAAAAAAAAAAZmYXJtZXIAAAAAABMAAAABAAAD7AAAABEAAAAL",
        "AAAAAAAAAAAAAAAVZ2V0X3lpZWxkX2FkanVzdG1lbnRzAAAAAAAAAQAAAAAAAAAGZmFybWVyAAAAAAATAAAAAQAAAAs=",
        "AAAAAAAAAAAAAAARc2V0X2V2ZW50X291dGNvbWUAAAAAAAADAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAACGV2ZW50X2lkAAAAEQAAAAAAAAAHb3V0Y29tZQAAAAALAAAAAQAAA+kAAAABAAAH0AAAAApXYWdlckVycm9yAAA=",
        "AAAAAAAAAAAAAAAEcGluZwAAAAAAAAABAAAAEA==" ]),
      options
    )
  }
  public readonly fromJSON = {
    initialize: this.txFromJSON<Result<boolean>>,
        place_wager: this.txFromJSON<Result<i128>>,
        get_farmer_wagers: this.txFromJSON<Map<string, i128>>,
        get_yield_adjustments: this.txFromJSON<i128>,
        set_event_outcome: this.txFromJSON<Result<boolean>>,
        ping: this.txFromJSON<string>
  }
}