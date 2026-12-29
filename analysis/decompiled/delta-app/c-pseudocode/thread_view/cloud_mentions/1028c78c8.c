// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::cloud_mentions::client_api_share_error
// Address: 0x1028c78c8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

undefined16 __RNvNtCs8IpwkmZUuEM_11thread_view14cloud_mentions22client_api_share_error(unsigned long *a0)
{
  char v1 [16]; // x19 | x1:x0
  unsigned long v2; // x8
  
  v2 = *a0;
  if (0 <= (long)v2)
    v2 = 3;
  *(unsigned long *)v1 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs6yS0ENs1wZ3_16cloud_api_client14ClientApiErrorE4fromCs8IpwkmZUuEM_11thread_view();
  *(unsigned long *)&v1[8] = 0x50503010101 >> ((v2 & 7) << 3);
  return *(unsigned __int128 *)v1;
}
