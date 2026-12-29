// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::worktrees::WorktreeAttachment>::worktree_ref
// Address: 0x10533dd30; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs7_NtCsd3o7nXBhynO_6thread9worktreesNtB5_18WorktreeAttachment12worktree_ref(mut a0: *mut struct_105, mut a1: *mut struct_104)
{
  let mut v1: u64; // x8
  let mut v2: u64; // x12
  let mut v3: bool; // cy | tmpcy
  let mut v4: u64; // x10
  let mut v5: u64; // q0 | x9
  let mut v6: [u8; 16]; // q1
  
  v3 = (*a1).field_0x0 <= 1;
  if CARRY8(!((*a1).field_0x8 + !v3 as u64),v3 as u64) {
    v5 = (*a1).field_0xa8;
    (*a0).field_0x70 = (*a1).field_0xa0;
    (*a0).field_0x78 = v5;
    v6 = *(&mut (*a1).field_0x60[0x10] as *mut [u8; 16]);
    *((*a0).field_0x30 as *mut [u8; 16]) = *((*a1).field_0x60 as *mut [u8; 16]);
    *(&mut (*a0).field_0x30[0x10] as *mut [u8; 16]) = v6;
    __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone((*a0).field_0x80,(*a1).field_0xb0);
    (*(*(*a1).field_0x80 as *mut *const ()))(&mut (*a0).field_0x30[0x20],(*a1).field_0x98,(*a1).field_0x88,(*a1).field_0x90);
    v5 = (*a1).field_0x58;
    (*a0).field_0x20 = (*a1).field_0x50;
    (*a0).field_0x28 = v5;
    v4 = (*a1).field_0xe0;
    v5 = (*a1).field_0x0;
    v1 = (*a1).field_0x8;
    v2 = (*a1).field_0x18;
    (*a0).field_0x10 = (*a1).field_0x10;
    (*a0).field_0x18 = v2;
    (*a0).field_0xa8 = v4;
    (*a0).field_0x0 = v5;
    (*a0).field_0x8 = v1;
    return;
  }
  (*a0).field_0x0 = 2;
  (*a0).field_0x8 = 0;
  return;
}
