// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <worktree_mount::MountReplicaIdentity>::new
// Address: 0x102f2f798; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_Cs22YO9kUvf1T_14worktree_mountNtB5_20MountReplicaIdentity3new(mut a0: *mut [u8; 16], mut a1: *mut [u8; 16])
{
  let mut v1: i64; // x1
  let mut v2: u64; // x8
  let mut v3: i64; // stack - 0x78 | x12
  let mut v4: i64; // x20
  let mut v5: u64; // q0
  let mut v6: u64; // d1
  let mut v7: [u8; 16]; // q1
  let mut v8: u64; // q1
  let mut v9: u64; // d2
  let mut v10: u64; // q2
  let mut v11: i64; // stack - 0x70 | x9
  let mut v12: *mut [u8; 16]; // stack - 0x68 | x13
  let mut v13: *mut i64; // stack - 0x60
  let mut v14: *mut [u8; 16]; // stack - 0x58 | x11
  let mut v15: i64; // d0 | ram 0x1096816d0 | stack - 0x50 | x8
  let mut v16: i64; // q0 | ram 0x1096816d8 | stack - 0x48 | x10
  let mut v17: u64; // d1 | ram 0x1096816e0 | stack - 0x40
  let mut v18: u64; // q1 | ram 0x1096816e8 | stack - 0x38
  let mut v19: u64; // stack - 0x30 | x10
  let mut v20: u64; // stack - 0x28
  
  v4 = *(&mut a1[2][8] as *mut i64);
  if *((v4 + 0x10) as *mut i64) != 0 { // branch-flip
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1096816f0);
  }
  else {
    *((v4 + 0x10) as *mut u64) = 0xffffffffffffffff;
    v11 = v4 + 0x18;
    v19 = *((v4 + 0x58) as *mut u64);
    v14 = &mut a1[3];
    v3 = *(*v14 as *mut i64) + 0x10;
    v12 = &mut a1[2];
    v15 = dat_1096816d0;
    v16 = dat_1096816d8;
    v17 = dat_1096816e0;
    v18 = dat_1096816e8;
    v20 = 0;
    v7 = a1[1];
    *a0 = *a1;
    a0[1] = v7;
    v13 = &mut a1[2][8] as *mut i64;
    __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext26finish_unsaved_delta_batch(&mut v3);
    if ((v15 != 0 && (v16 != 0)) && (v1 = v16 * 0x21 + 0x29, v1 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15 + v16 * -0x20 + -0x20,v1,8);
    }
    v2 = *((v4 + 0x10) as *mut i64) + 1;
    *((v4 + 0x10) as *mut u64) = v2;
    if v2 <= 0x7ffffffffffffffe {
      v9 = *((v4 + 0x460) as *mut u64);
      v10 = *((v4 + 0x468) as *mut u64);
      v5 = *((v4 + 0xb0) as *mut u64);
      v6 = *((v4 + 0xb8) as *mut u64);
      v8 = *((v4 + 0xc0) as *mut u64);
      *(a0[2] as *mut u64) = *((v4 + 0xa8) as *mut u64);
      *(&mut a0[2][8] as *mut u64) = v5;
      *(a0[3] as *mut u64) = v6;
      *(&mut a0[3][8] as *mut u64) = v8;
      *(a0[4] as *mut u64) = v9;
      *(&mut a0[4][8] as *mut u64) = v10;
      return;
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x109681c30); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
