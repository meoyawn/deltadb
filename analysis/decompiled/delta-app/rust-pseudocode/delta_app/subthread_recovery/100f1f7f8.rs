// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::subthread_recovery::show_recovery_error
// Address: 0x100f1f7f8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app18subthread_recovery19show_recovery_error(mut a0: u64, mut a1: *mut u8, mut a2: u64, mut a3: u64) // return-dupe x2
{
  let mut v1: [u8; 16]; // stack - 0xd8 | x1:x0
  let mut v2: u64; // stack - 0x140 | x2 | x9
  let mut v3: *mut u8; // stack - 0x118 | stack - 0xb8 | w8 | x0 | x19 | x8
  let mut v4: *mut u8; // stack - 0x118 | stack - 0x120 | stack - 0xb8 | x1 | x21
  let mut v5: [u8; 16]; // q0 | stack - 0x128 | stack - 0xe0 | x8
  let mut v6: u8; // stack - 0x41
  let mut v7: u8; // stack - 0x131 | tmpzr | w8 | zr
  let mut v8: u8; // stack - 0xb9 | w8
  let mut v9: u64; // stack - 0xf0 | x0
  let mut v10: *mut i64; // stack - 0xf8 | x0 | x19
  let mut v11: u64; // stack - 0x128 | stack - 0x140 | x9
  let mut v12: *mut i64; // x0 | x19
  let mut v13: *mut u8; // x0 | x19
  let mut v14: i64; // tmp_ldxn | x8
  let mut v15: *mut u8; // stack - 0x130 | x8
  let mut v16: *mut u8; // stack - 0x118 | stack - 0x120 | x1 | x21 | x8
  let mut v17: *mut *const (); // stack - 0x110 | x0
  let mut v18: *mut u8; // sp | stack - 0x108
  let mut v19: *mut *const (); // stack - 0x100
  let mut v20: *mut i64; // stack - 0xe8 | x1 | x8
  let mut v21: *mut u8; // stack - 0x120 | stack - 0xd0 | x8
  let mut v22: *mut *mut u8; // stack - 0xb0 | x10 | x9
  let mut v23: *mut u8; // d0 | stack - 0xa8 | x8
  let mut v24: u64; // q0 | ram 0x1073975a8 | stack - 0xa0
  let mut v25: *mut u8; // stack - 0x98
  let mut v26: u64; // d0 | ram 0x1073975b0 | stack - 0x90
  let mut v27: u64; // q0 | ram 0x1073975b8 | stack - 0x88
  let mut v28: *mut u8; // stack - 0x80
  let mut v29: u64; // stack - 0x78
  let mut v30: u64; // d0 | ram 0x107811be8 | stack - 0x70
  let mut v31: u64; // stack - 0x68
  let mut v32: *mut *mut u8; // stack - 0x60 | x9
  let mut v33: *mut u8; // stack - 0x58 | x8
  let mut v34: u64; // stack - 0x50
  
  v2 = a2;
  __RNvNtCsd3o7nXBhynO_6thread9worktrees34history_replay_diagnostic_metadata(&mut v3,&mut v2);
  v7 = v3 != 0xffffffffffffffff as *mut u8;
  if (v7 as bool && (__RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8hsSsqM5tuH_9delta_app(&mut v3), dat_109a3e0f8 != 0)) {
    v17 = __RNvXs4_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v19 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v1._8_8_ = 0;
    v1._0_8_ = v5._8_8_;
    v5._0_16_ = v1._0_16_ << 0x40;
    v28 = 0x107bb8422 as *mut u8;
    v29 = 0x1d;
    v32 = &mut v4;
    v31 = 0x107814a44;
    v3 = core::ptr::null_mut__;
    v22 = 0x107bb8422 as *mut *mut u8;
    v23 = dat_1073975a0 as *mut u8;
    v24 = dat_1073975a8;
    v25 = _crates_delta_src_subthread_recovery_rs_;
    v26 = dat_1073975b0;
    v27 = dat_1073975b8;
    v30 = dat_107811be8;
    v33 = v5;
    v34 = 0x10953c088;
    v4 = a1;
    v18 = &mut v2;
    __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(&mut v6,&mut v3);
  }
  v15 = &mut v7;
  v11 = v2;
  v16 = a1;
  __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v3,a0);
  if v3 as i32 == 0 {
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v3);
    v13 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs8hsSsqM5tuH_9delta_app(0x107812e10,0xf,&mut v3) as *mut u8;
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v11);
    v3 = v13;
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v3);
    return;
  }
  v18 = v23 as *mut u64;
  v19 = v24 as *mut *const ();
  v4 = v3;
  v17 = v22 as *mut *const ();
  v5._8_8_ = v11;
  v5._0_8_ = v15 as u64;
  v21 = v16;
  v12 = __RNvMNtNtCsknDSj2gI8Pz_4gpui3app13async_contextNtB2_8AsyncApp3app(a3) as *mut i64;
  v10 = v12;
  v1._0_16_ = __RNvMNtCsknDSj2gI8Pz_4gpui3appNtB2_7AppCell10borrow_mut(&mut v12[2],0x109561f20);
  v20 = SUB168(v1._0_16_,8);
  v9 = SUB168(v1._0_16_,0);
  v8 = 0;
  v3 = v5;
  v22 = &mut v4;
  v23 = &mut v8;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v9,&mut v4,0x107812b1e,0x16,&mut v3,0x109562508);
  if v8 & 1 == 0 {
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109561f78); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  if v5._0_8_ != 0 {
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v5 as u64 | 8);
  }
  __RNvXs_NtCsbVEi6q7nGrQ_7slotmap5basicINtB4_4SlotINtNtNtCs8Mbv00yxnRz_4core4sync6atomic6AtomicjEENtNtNtBQ_3ops4drop4Drop4dropCsknDSj2gI8Pz_4gpui(&mut v9);
  *v20 = *v20 + 1;
  v14 = *v12;
  *v12 = v14 + -1;
  if v14 + -1 == 0 {
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCsknDSj2gI8Pz_4gpui3app7AppCellE9drop_slowBH_(&mut v10);
  }
  __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v4);
  if v17 == 0xffffffffffffffff as *mut *const () {
    return;
  }
  v14 = *(&mut v17[8] as *mut i64);
  *(&mut v17[8] as *mut i64) = v14 + -1;
  LORelease();
  if v14 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,0x50,8);
  return;
}
