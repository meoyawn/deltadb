// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::agent_connections::AgentConnectionError>::is_connection_ended
// Address: 0x1035c7784; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

bool __RNvMNtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB2_20AgentConnectionError19is_connection_ended(unsigned long *a0)
{
  unsigned long v1; // x8 | x9
  long v2; // x10
  
  v1 = *a0;
  v2 = v1 + 0x7ffffffffffffff5;
  if (v1 <= 0x800000000000000a)
    v2 = 5;
  if (v2 != 6) {
    if (v2 == 5)
      return v1 == 0x800000000000000a;
    return v2 == 3;
  }
  if (a0[1] == 1)
    return 1;
  if ((a0[1] == 6) && (v1 = a0[2], __RNvNtCsyfgCmyKzsM_21agent_client_protocol7jsonrpc28is_incoming_transport_closed(v1 + 0x10) & 1))
    return 1;
  return 0;
}
