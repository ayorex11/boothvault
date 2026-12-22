// Network and contract settings. Override with VITE_* variables in frontend/.env if you redeploy.
export const NETWORK_PASSPHRASE = 'Test SDF Network ; September 2015'
export const RPC_URL = import.meta.env.VITE_RPC_URL || 'https://soroban-testnet.stellar.org'
export const CONTRACT_ID =
  import.meta.env.VITE_CONTRACT_ID || 'CCF7C6Z55YOE5VLXM7KC3XAQIDMARUNLV3NHRXA42YMVYZWNKUS5SAQB'
export const TOKEN_ID =
  import.meta.env.VITE_TOKEN_ID || 'CBIELTK6YBZJU5UP2WWQEUCYKLPU6AUNZ2BQ4WWFEIE3USCIHMXQDAMA'
export const EXPLORER = 'https://stellar.expert/explorer/testnet'
// Public, funded testnet account used only to simulate read-only contract calls.
export const READ_ACCOUNT = 'GCX72CQE22QXUTBX2EATA4HOPYVG4D3M7BA4PD3C7Z3PZTBSX72U2B63'
// The account that can resolve disputes (set when the contract was deployed).
export const ADMIN_ADDRESS = import.meta.env.VITE_ADMIN_ADDRESS || 'GCX72CQE22QXUTBX2EATA4HOPYVG4D3M7BA4PD3C7Z3PZTBSX72U2B63'
