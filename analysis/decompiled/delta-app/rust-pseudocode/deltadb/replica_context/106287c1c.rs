// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::replica_context::ReplicaContext>::worktree_snapshot_at_version
// Address: 0x106287c1c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext28worktree_snapshot_at_version(mut a0: *mut (), mut a1: *mut u64, mut a2: *mut [u8; 16])
{
  let mut v1: i64; // x8
  let mut v2: i64; // tmp_ldxn | x10
  let mut v3: *mut u64; // x0 | x9
  let mut v4: u64; // d0 | stack - 0x30 | x8
  let mut v5: *mut i64; // x10
  let mut v6: u64; // q0 | x20
  let mut v7: [u8; 16]; // q0 | stack - 0x60
  let mut v8: u64; // d0 | d1 | q1 | stack - 0x80
  let mut v9: [u8; 16]; // q1 | stack - 0x50
  let mut v10: u64; // q0 | q1 | stack - 0x78
  let mut v11: u64; // d1 | d2 | stack - 0x70
  let mut v12: [u8; 16]; // q2 | stack - 0x40
  let mut v13: u64; // q1 | q2 | stack - 0x68
  let mut v14: u64; // d0 | stack - 0x60
  let mut v15: u64; // q0 | stack - 0x58
  let mut v16: u64; // d1 | stack - 0x50
  let mut v17: u64; // q1 | stack - 0x48
  let mut v18: u64; // d0 | stack - 0x40
  let mut v19: u64; // q0 | stack - 0x38
  
  v1 = *((a0 as i64 + 8) as *mut i64);
  v3 = *((a0 as i64 + 0x10) as *mut *mut u64);
  v5 = *v3 as *mut i64;
  v2 = *v5;
  *v5 = v2 + 1;
  if 0 <= v2 {
    v6 = *v3;
    v7 = *((v1 + 0x448) as *mut [u8; 16]);
    v8 = *((v1 + 0x90) as *mut u64);
    v10 = *((v1 + 0x98) as *mut u64);
    v11 = *((v1 + 0xa0) as *mut u64);
    v13 = *((v1 + 0xa8) as *mut u64);
    v9 = *a2;
    v12 = a2[1];
    v4 = *(a2[2] as *mut u64);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xaa0,8) as *mut u64;
    if v3 != core::ptr::null_mut__ {
      v14 = SUB168(v7,0);
      v15 = SUB168(v7,8);
      v16 = SUB168(v9,0);
      v17 = SUB168(v9,8);
      *v3 = v14;
      v3[1] = v15;
      v3[2] = v16;
      v3[3] = v17;
      v18 = SUB168(v12,0);
      v19 = SUB168(v12,8);
      v3[4] = v18;
      v3[5] = v19;
      v3[6] = v4;
      v3[7] = v6;
      v3[8] = v8;
      v3[9] = v10;
      v3[10] = v11;
      v3[0xb] = v13;
      v8 = a1[1];
      v4 = a1[2];
      v6 = a1[3];
      v3[0xc] = *a1;
      v3[0xd] = v8;
      v3[0xe] = v4;
      v3[0xf] = v6;
      *((v3 as i64 + 0x81) as *mut u16) = 0;
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xaa0);
  }
  (*(SoftwareBreakpoint(1,0x106287cd4) as *mut *const ()))(); // jump-as-call
  return;
}
