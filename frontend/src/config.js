// Network and contract settings. Override with VITE_* variables in frontend/.env if you redeploy.
export const NETWORK_PASSPHRASE = 'Test SDF Network ; September 2015'
export const RPC_URL = import.meta.env.VITE_RPC_URL || 'https://soroban-testnet.stellar.org'
export const CONTRACT_ID =
  import.meta.env.VITE_CONTRACT_ID || 'CCWF2IY57EYOXTXDCYQV4V2HPYXGYR5KVZIDSPGL2NACSBSRTF4SOSMQ'
export const TOKEN_ID =
  import.meta.env.VITE_TOKEN_ID || 'CCRGHKHK2N63KEAGNMTLUYBLSKOV2YWESPAFXAZLY23VY4KCGJHDB4EC'
export const EXPLORER = 'https://stellar.expert/explorer/testnet'
// Public, funded testnet account used only to simulate read-only contract calls.
export const READ_ACCOUNT = 'GACANLDJRLMCBE5W7VFRBV5T44ISAZZFJSPRGIP3B6CSTWHVHPJTTNQ6'
// The account that can resolve disputes (set when the contract was deployed).
export const ADMIN_ADDRESS = import.meta.env.VITE_ADMIN_ADDRESS || 'GACANLDJRLMCBE5W7VFRBV5T44ISAZZFJSPRGIP3B6CSTWHVHPJTTNQ6'
