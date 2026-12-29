// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::DeltaWindow>::finish_creating_subthread
// Address: 0x100c8a3f0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow25finish_creating_subthread(mut a0: u64, mut a1: u64, mut a2: *mut (), mut a3: u64, mut a4: u64)
{
  let mut v1: [u64; 6]; // stack - 0x1490
  let mut v2: [u8; 1056]; // stack - 0x1460
  let mut v3: u64; // stack - 0x1040
  
  v3 = 0;
  v1[0] = 0;
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(v1,a2);
  memcpy(v2,a2,0x1420);
  __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow26register_created_subthread(a0,v2,a4);
  __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow33open_subthread_with_parent_scroll(a0,a1,v1,0,0,1,a3,a4);
  return;
}
