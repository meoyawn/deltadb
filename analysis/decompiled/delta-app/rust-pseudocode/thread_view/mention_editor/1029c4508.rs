// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread_view::mention_editor::MentionEditor>::diff
// Address: 0x1029c4508; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs8IpwkmZUuEM_11thread_view14mention_editorNtB2_13MentionEditor4diff(mut a0: *mut u64, mut a1: u64, mut a2: *mut struct_108)
{
  let mut v1: u8; // stack - 0x78 | w21
  let mut v2: [u8; 16]; // q1 | stack - 0x50
  let mut v3: u8; // stack - 0x70
  let mut v4: *mut [u8; 16]; // x0 | x22
  let mut v5: [u8; 16]; // d0 | q0
  let mut v6: u64; // d0 | q0 | stack - 0x63 | stack - 0x6f
  let mut v7: u64; // q0 | stack - 0x5b
  let mut v8: [u8; 7]; // stack - 0x77
  let mut v9: [u8; 7]; // stack - 0x6f
  let mut v10: u8; // stack - 0x68
  let mut v11: u32; // stack - 0x67 | w8
  let mut v12: [u8; 3]; // stack - 0x63
  let mut v13: [u8; 5]; // stack - 0x60
  let mut v14: [u8; 3]; // stack - 0x5b
  let mut v15: [u8; 5]; // stack - 0x58
  let mut v16: [u8; 3]; // stack - 0x53
  let mut v17: [u8; 16]; // q2 | stack - 0x40
  
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v2);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
  if v4 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v5._8_8_ = 1;
  v5._0_8_ = 1;
  *v4 = v5._0_16_;
  v4[1] = v2._0_16_;
  v4[2] = v17._0_16_;
  v1 = (*a2).field_0x0;
  if 3 <= v1 {
    if v1 != 3 { // branch-flip
      if v1 != 4 { // branch-flip
        (*(*(*a2).field_0x8 as *mut *const ()))(&mut v3,&mut a2[1],(*a2).field_0x10,(*a2).field_0x18);
      }
      else {
        __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecTNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelNtCsd3o7nXBhynO_6thread18FollowedBranchBaseEENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8IpwkmZUuEM_11thread_view(&mut v3,&mut (*a2).field_0x8);
      }
    }
    else {
      v6 = *((&mut (*a2).field_0x10 as i64 + 5) as *mut u64);
      v7 = *((&mut (*a2).field_0x18 as i64 + 5) as *mut u64);
      v13 = ((v6 as u64) >> 0x18) as [u8; 5];
      v12 = v6 as [u8; 3];
      v15 = ((v7 as u64) >> 0x18) as [u8; 5];
      v14 = v7 as [u8; 3];
      v6 = *((&mut (*a2).field_0x8 as i64 + 1) as *mut u64);
      v3 = ((*((*a2).field_0x1 as *mut u64) as u64) >> 0x38) as u8;
      v8 = *((*a2).field_0x1 as *mut u64) as [u8; 7];
      v10 = ((v6 as u64) >> 0x38) as u8;
      v9 = v6 as [u8; 7];
      v11 = *((&mut (*a2).field_0x10 as i64 + 1) as *mut u32);
    }
  }
  a0[5] = v4 as u64;
  a0[6] = 0x109653038;
  a0[4] = CONCAT35(v16,v15);
  *a0 = CONCAT71(v8,v1);
  a0[1] = CONCAT71(v9,v3);
  a0[2] = CONCAT35(v12,CONCAT41(v11,v10));
  a0[3] = CONCAT35(v14,v13);
  return;
}
