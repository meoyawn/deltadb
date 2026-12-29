// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <worktree_mount::MountLedgerState>::checkout_bindings
// Address: 0x102f2f458; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_Cs22YO9kUvf1T_14worktree_mountNtB5_16MountLedgerState17checkout_bindings(mut a0: *mut i64, mut a1: *mut struct_114, mut a2: i64, mut a3: i64)
{
  let mut v1: *mut i64; // x9
  let mut v2: i64; // x10
  let mut v3: i64; // d0 | x9
  
  v1 = (*a1).field_0x0;
  v2 = (*a1).field_0x8;
  *a0 = v1 as i64;
  v3 = *v1;
  a0[1] = CONCAT17(-(0 <= v3),CONCAT16(-(b'\0' <= (((v3 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v3 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v3 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v3 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v3 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v3 as u64) >> 8) as u8)),-(b'\0' <= (v3 as u8))))))))) & 0x8080808080808080;
  a0[2] = &mut v1[1] as i64;
  v3 = (*a1).field_0x18;
  a0[3] = v1 as i64 + v2 + 1;
  a0[4] = v3;
  a0[5] = a2;
  a0[6] = a3;
  return;
}
