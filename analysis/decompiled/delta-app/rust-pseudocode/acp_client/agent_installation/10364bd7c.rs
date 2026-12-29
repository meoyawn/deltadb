// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::agent_installation::UpdateCheck>::new
// Address: 0x10364bd7c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCslNuI3ivjBNK_10acp_client18agent_installationNtB4_11UpdateCheck3new(mut a0: *mut u64, mut a1: *mut u64, mut a2: *mut u64, mut a3: u64, mut a4: u32)
{
  let mut v1: [i32; 2]; // stack - 0x48 | w8
  let mut v2: u64; // stack - 0x58 | x2
  let mut v3: u64; // d1 | x9
  let mut v4: u64; // q0 | stack - 0x40 | x8 | x9
  let mut v5: u64; // q0 | q1
  let mut v6: u32; // stack - 0x50 | w3
  let mut v7: u64; // stack - 0x40 | x9
  
  v2 = a3;
  v6 = a4;
  __RNvMs5_NtCs82bWklYMk3w_3std4timeNtB5_10SystemTime14duration_since(v1,&mut v2,0,0);
  v4 = a1[1];
  v3 = a1[2];
  v5 = a1[3];
  a0[3] = *a1;
  a0[4] = v4;
  v4 = 0;
  if v1[0] == 0 {
    v4 = v7;
  }
  a0[5] = v3;
  a0[6] = v5;
  v3 = a1[4];
  v5 = a2[1];
  *a0 = *a2;
  a0[1] = v5;
  a0[2] = a2[2];
  a0[7] = v3;
  a0[8] = v4;
  return;
}
