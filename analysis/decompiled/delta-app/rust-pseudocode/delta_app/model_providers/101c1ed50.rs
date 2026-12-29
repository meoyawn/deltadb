// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::model_providers::open_ai_subscribed::OpenAiSubscribedModelProvider>::sign_in
// Address: 0x101c1ed50; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtNtCsf6Ugp14WWaS_9delta_app15model_providers18open_ai_subscribedNtB4_29OpenAiSubscribedModelProvider7sign_in(mut a0: *mut (), mut a1: *mut struct_152) // return-dupe x2
{
  let mut v1: u32; // w21
  let mut v2: u32; // w22
  let mut v3: u32; // tmp
  let mut v4: u32; // tmp
  let mut v5: i64; // stack - 0xc0 | x8
  let mut v6: u64; // d0 | stack - 0xe0
  let mut v7: [u8; 16]; // q1 | stack - 0xa8
  let mut v8: i64; // tmp_ldxn | x24 | x8
  let mut v9: i64; // tmp_ldxn | x8
  let mut v10: *mut struct_151; // x0 | x23
  let mut v11: *mut struct_34; // x0
  let mut v12: i64; // x19
  let mut v13: [u8; 16]; // q0 | stack - 0xf0 | x1:x0
  let mut v14: u64; // d2 | stack - 0xf0
  let mut v15: u64; // q2 | stack - 0xe8
  let mut v16: u64; // q0 | stack - 0xd8
  let mut v17: u64; // d1 | stack - 0xd0
  let mut v18: u64; // q1 | stack - 0xc8
  let mut v19: i64; // stack - 0xb8 | x9
  let mut v20: [u8; 16]; // q2 | stack - 0x98
  let mut v21: [u8; 16]; // q4 | stack - 0x88
  let mut v22: [u8; 16]; // q3 | stack - 0x78
  let mut v23: u64; // d1 | stack - 0x68
  let mut v24: u64; // q1 | stack - 0x60
  let mut v25: u64; // d2 | stack - 0x58
  let mut v26: u64; // q2 | stack - 0x50
  let mut v27: u64; // stack - 0x48 | x8
  
  if *((a0 as i64 + 0x260) as *mut u8) & 1 != 0 {
    return;
  }
  v12 = (*a1).field_0x0;
  v13 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v12 + 0x28,*((a0 as i64 + 0x150) as *mut u32),*((a0 as i64 + 0x154) as *mut u32));
  if (SUB168(v13,0) != 0 && ((**((SUB168(v13,8) + 0x18) as *mut *mut *const ()))(&mut v5), v19 == 0x22a9e62a4aef519b && v5 == 0x24dcddb6fbfbadb6)) {
    if *((SUB168(v13,0) + 0x491) as *mut u8) & 1 != 0 {
      return;
    }
    *((a0 as i64 + 0x260) as *mut u8) = 1;
    if (*((a0 as i64 + 0x1d0) as *mut u8) != 0xff && (0x19 <= *((a0 as i64 + 0x1d0) as *mut u8))) {
      v8 = **((a0 as i64 + 0x1d8) as *mut *mut i64);
      **((a0 as i64 + 0x1d8) as *mut *mut i64) = v8 + -1;
      LORelease();
      if v8 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(a0 as i64 + 0x1d8);
      }
    }
    *((a0 as i64 + 0x1d0) as *mut u8) = 0xff;
    v1 = (*a1).field_0x8;
    v2 = (*a1).field_0xc;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v12,v1,v2);
    v8 = **((a0 as i64 + 0x170) as *mut *mut i64);
    **((a0 as i64 + 0x170) as *mut *mut i64) = v8 + 1;
    if v8 < 0 {
      (*(SoftwareBreakpoint(1,0x101c1ef8c) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    v13 = *((a0 as i64 + 0x170) as *mut [u8; 16]);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,a0 as i64 + 0x150);
    v8 = (*a1).field_0x10;
    if (v8 != -1 && (v9 = *((v8 + 8) as *mut i64), *((v8 + 8) as *mut i64) = v9 + 1, v9 < 0)) {
      (*(SoftwareBreakpoint(1,0x101c1ef8c) as *mut *const ()))();
      return;
    }
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v7,v12,0x1095e6f70);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x4f8,8) as *mut struct_151;
    if v10 != core::ptr::null_mut__ { // branch-flip
      v14 = SUB168(v13,0);
      v15 = SUB168(v13,8);
      (*v10).field_0x0 = v14;
      (*v10).field_0x8 = v15;
      (*v10).field_0x10 = v6;
      (*v10).field_0x18 = v16;
      (*v10).field_0x20 = v17;
      (*v10).field_0x28 = v18;
      v9 = a1[1].field_0x0;
      v3 = a1[1].field_0x8;
      v4 = a1[1].field_0xc;
      *(&mut (*v10).field_0x40[0x40] as *mut [u8; 16]) = v22._0_16_;
      (*v10).field_0x90 = v23;
      (*v10).field_0x98 = v24;
      (*v10).field_0xa0 = v25;
      (*v10).field_0xa8 = v26;
      *(&mut (*v10).field_0x40[0] as *mut i64) = v9;
      *(&mut (*v10).field_0x40[8] as *mut u32) = v3;
      *(&mut (*v10).field_0x40[0xc] as *mut u32) = v4;
      *(&mut (*v10).field_0x40[0x10] as *mut [u8; 16]) = v7._0_16_;
      (*v10).field_0x30 = v1;
      (*v10).field_0x34 = v2;
      (*v10).field_0x38 = v8;
      (*v10).field_0xb0 = v27;
      *(&mut (*v10).field_0x40[0x20] as *mut [u8; 16]) = v20._0_16_;
      *(&mut (*v10).field_0x40[0x30] as *mut [u8; 16]) = v21._0_16_;
      (*v10).field_0x4f0 = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut struct_34;
      if v11 != core::ptr::null_mut__ {
        (*v11).field_0x0 = v10 as *mut u64;
        (*v11).field_0x8 = 0x1095e0b00;
        __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECsf6Ugp14WWaS_9delta_app(&mut v5,v12 + 0x298,v11,0x1095e0900,0x1095e6f70);
        __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCsf6Ugp14WWaS_9delta_app(&mut v5);
        return;
      }
    }
    else {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x4f8);
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::model_providers::grok::auth::Stateentity_released_,4,_delta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::model_providers::grok::auth::Stateentity_released_,0x26,0x1095e0888);
  (*(SoftwareBreakpoint(1,0x101c1ef8c) as *mut *const ()))();
  return;
}
