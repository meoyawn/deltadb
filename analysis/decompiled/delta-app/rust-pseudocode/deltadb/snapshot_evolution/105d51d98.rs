// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::snapshot_evolution::SnapshotEvolutionId>::from_bytes
// Address: 0x105d51d98; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs3D23YHuNlAj_7deltadb18snapshot_evolutionNtB2_19SnapshotEvolutionId10from_bytes(mut a0: *mut struct_8)
{
  let mut v1: i32; // stack - 0x60 | w8
  let mut v2: [i32; 5]; // stack - 0x40 | stack - 0x60 | w8
  let mut v3: u64; // d0 | stack - 0x5c | stack - 0x70
  let mut v4: u64; // q0 | stack - 0x54 | stack - 0x68
  let mut v5: u64; // stack - 0x4c | x9
  let mut v6: u32; // stack - 0x44 | w9
  let mut v7: u64; // stack - 0x2c | stack - 0x4c | x9
  let mut v8: u32; // stack - 0x24 | stack - 0x44 | w9
  
  __RNvMNtCsghpBqRFaYSg_4uuid7builderNtB4_4Uuid10from_slice(&mut v1);
  if v1 == -1 {
    *((*a0).field_0x1 as *mut u64) = v3;
    *((&mut (*a0).field_0x8 as i64 + 1) as *mut u64) = v4;
    (*a0).field_0x0 = 0;
    return;
  }
  v7 = v5;
  v8 = v6;
  v2[0] = v1;
  (*a0).field_0x8 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsghpBqRFaYSg_4uuid5error5ErrorE4fromCs3D23YHuNlAj_7deltadb(v2);
  (*a0).field_0x0 = 1;
  return;
}
