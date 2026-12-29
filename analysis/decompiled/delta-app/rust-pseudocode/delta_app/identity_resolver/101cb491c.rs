// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::identity_resolver::IdentityResolver>::new
// Address: 0x101cb491c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCsf6Ugp14WWaS_9delta_app17identity_resolverNtB2_16IdentityResolver3new(mut a0: *mut (), mut a1: *mut u32, mut a2: u64, mut a3: *mut (), mut a4: *mut struct_31, mut a5: *mut ()) // return-dupe x2
{
  let mut v1: *mut u32; // stack - 0x100 | x0 | x19 | x25
  let mut v2: *mut (); // stack - 0xf8 | x2 | x22 | x24 | x27 | x8
  let mut v3: i64; // stack - 0xe0 | x8
  let mut v4: u64; // d0 | stack - 0xd0
  let mut v5: i64; // tmp_ldxn | x0 | x21 | x8
  let mut v6: i64; // tmp_ldxn | x8
  let mut v7: *mut struct_32; // x0
  let mut v8: u64; // tmp_ldxn | x11 | x8
  let mut v9: *mut i64; // x23
  let mut v10: *mut u32; // x0 | x19 | x25
  let mut v11: *mut i64; // x26
  let mut v12: [u8; 16]; // q0 | stack - 0xf0 | x1:x0
  let mut v13: u64; // d0 | stack - 0xf0
  let mut v14: u64; // q0 | stack - 0xe8
  let mut v15: i64; // stack - 0xd8 | x9
  let mut v16: u64; // q0 | stack - 0xc8
  let mut v17: u64; // d1 | stack - 0xc0
  let mut v18: u64; // q1 | stack - 0xb8
  let mut v19: [u8; 16]; // q1 | stack - 0xb0
  let mut v20: [u8; 16]; // q0 | stack - 0xa0
  let mut v21: u64; // d0 | stack - 0x90
  let mut v22: u64; // q0 | stack - 0x88
  let mut v23: u64; // d1 | stack - 0x80
  let mut v24: u64; // q1 | stack - 0x78
  let mut v25: u64; // stack - 0x70 | x9
  
  v12 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a5 as i64 + 0x28,*a1,a1[1]);
  if (SUB168(v12,0) == 0 || ((**((SUB168(v12,8) + 0x18) as *mut *mut *const ()))(&mut v3), v15 != 0x22a9e62a4aef519b || v3 != 0x24dcddb6fbfbadb6)) {
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,_delta_app::cloud_session::CloudSessionentity_releasedfailed_to_decryptinternal_error__entered_unreachable_codegithub_login_,0x26,s_1095ea058); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v11 = *((SUB168(v12,0) + 0x430) as *mut *mut i64);
  v8 = v11[2];
  if v8 <= 0xffffffffffffffef && v8 & 8 == 0 {
    if v11[2] == v8 {
      v11[2] = v8 + 0x10;
      /* kuna: unstructured goto to label_101cb49e8 */ panic!("kuna: unstructured goto to label_101cb49e8");
    }
  }
  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(&mut v11[2],0);
// label_101cb49e8:
  v10 = v11[0xc] as *mut u32;
  v8 = v11[2];
  v11[2] = v8 - 0x10;
  LORelease();
  if v8 & 0xfffffffffffffff2 == 0x12 {
    /* kuna: unstructured goto to label_101cb4be4 */ panic!("kuna: unstructured goto to label_101cb4be4");
  }
  v5 = *v11;
  *v11 = v5 + 1;
  v1 = a1;
  v2 = a0;
  while  {
    a0 = a3;
    a1 = v10;
    0 <= v5
  } {
    v8 = (*a4).field_0x10;
    if (0xfffffffffffffff0 <= v8 || ((v8 as u32) >> 3 & 1 != 0)) {
// label_101cb4a3c:
      __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(&mut (*a4).field_0x10,0);
    }
    else {
      if (*a4).field_0x10 != v8 {
        /* kuna: unstructured goto to label_101cb4a3c */ panic!("kuna: unstructured goto to label_101cb4a3c");
      }
      (*a4).field_0x10 = v8 + 0x10;
    }
    v5 = (*a4).field_0x38;
    v8 = (*a4).field_0x10;
    (*a4).field_0x10 = v8 - 0x10;
    LORelease();
    if v8 & 0xfffffffffffffff2 != 0x12 { // branch-flip
      v6 = (*a4).field_0x0;
      (*a4).field_0x0 = v6 + 1;
    }
    else {
      __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(&mut (*a4).field_0x10);
      v6 = (*a4).field_0x0;
      (*a4).field_0x0 = v6 + 1;
    }
    if v6 <= -1 {
      break;
    }
    v9 = *((a5 as i64 + 0x278) as *mut *mut i64);
    v6 = *v9;
    *v9 = v6 + 1;
    if v6 < 0 {
      break;
    }
    v12 = *((a5 as i64 + 0x280) as *mut [u8; 16]);
    v6 = **((a5 as i64 + 0x288) as *mut *mut i64);
    **((a5 as i64 + 0x288) as *mut *mut i64) = v6 + 1;
    if v6 < 0 {
      break;
    }
    a3 = *((a5 as i64 + 0x290) as *mut *mut ());
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v4,a5,s_1095ee050);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x390,0x10) as *mut u32;
    if v10 != core::ptr::null_mut__ { // branch-flip
      *(&mut v10[0xb4] as *mut *mut i64) = v11;
      *(&mut v10[0xb6] as *mut *mut u32) = a1;
      *(&mut v10[0xb8] as *mut u64) = a2;
      *(&mut v10[0xba] as *mut *mut ()) = a0;
      *(&mut v10[0xbc] as *mut *mut struct_31) = a4;
      *(&mut v10[0xbe] as *mut *mut i64) = v9;
      v13 = SUB168(v12,0);
      v14 = SUB168(v12,8);
      *(&mut v10[0xc0] as *mut u64) = v13;
      *(&mut v10[0xc2] as *mut u64) = v14;
      *(&mut v10[0xc4] as *mut *mut ()) = a3;
      *(&mut v10[0xde] as *mut u64) = v25;
      *(&mut v10[0xd6] as *mut u64) = v21;
      *(&mut v10[0xd8] as *mut u64) = v22;
      *(&mut v10[0xda] as *mut u64) = v23;
      *(&mut v10[0xdc] as *mut u64) = v24;
      *(&mut v10[0xc6] as *mut u64) = v4;
      *(&mut v10[200] as *mut u64) = v16;
      *(&mut v10[0xca] as *mut u64) = v17;
      *(&mut v10[0xcc] as *mut u64) = v18;
      *(&mut v10[0xce] as *mut [u8; 16]) = v19._0_16_;
      *(&mut v10[0xd2] as *mut [u8; 16]) = v20._0_16_;
      *(&mut v10[0xe0] as *mut u8) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut struct_32;
      if v7 != core::ptr::null_mut__ {
        (*v7).field_0x0 = v10;
        (*v7).field_0x8 = 0x1095ea500;
        __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECsf6Ugp14WWaS_9delta_app(v2,a5 as i64 + 0x298,v7,0x1095e9f08,s_1095ee050);
        *((v2 as i64 + 0x10) as *mut *mut struct_31) = a4;
        *((v2 as i64 + 0x18) as *mut i64) = v5;
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v1);
        v5 = *(&mut v1[2] as *mut i64);
        if v5 == -1 {
          return;
        }
        v6 = *((v5 + 8) as *mut i64);
        *((v5 + 8) as *mut i64) = v6 + -1;
        LORelease();
        if v6 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,0x50,8);
          return;
        }
        return;
      }
    }
    else {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x390);
      v10 = a1;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
// label_101cb4be4:
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(&mut v11[2]);
    v5 = *v11;
    *v11 = v5 + 1;
    v1 = a1;
    v2 = a0;
  }
  (*(SoftwareBreakpoint(1,0x101cb4c14) as *mut *const ()))(); // jump-as-call
  return;
}
