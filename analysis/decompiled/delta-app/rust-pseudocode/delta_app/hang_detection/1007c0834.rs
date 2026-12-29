// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::hang_detection::start
// Address: 0x1007c0834; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app14hang_detection5start(mut a0: u64, mut a1: i64)
{
  let mut v1: u64; // stack - 0x158 | x20
  let mut v2: u64; // stack - 0x280 | x23
  let mut v3: [u8; 16]; // q0 | stack - 0x158 | stack - 0x160 | stack - 0x278 | x1 | x19 | x20
  let mut v4: *mut u64; // x0
  let mut v5: u64; // x1
  let mut v6: u64; // stack - 0x160 | x1 | x19
  let mut v7: i64; // x9
  let mut v8: u32; // ram 0x1099e80f8 | stack - 0x68 | w1 | w22
  let mut v9: [u8; 16]; // x1:x0
  let mut v10: [u8; 12]; // w1:x0
  let mut v11: [u8; 16]; // q0 | stack - 0x278
  let mut v12: *mut i64; // stack - 0x268 | x8
  let mut v13: *mut i64; // stack - 0x150 | stack - 0x160 | stack - 0x268 | x8
  let mut v14: u64; // stack - 0x148
  let mut v15: u64; // ram 0x1099e80f0 | stack - 0x70 | x0 | x21
  let mut v16: u32; // ram 0x1099e80f8 | stack - 0x68 | w1 | w22
  let mut v17: u64; // stack - 0x60
  let mut v18: u64; // stack - 0x58
  let mut v19: *mut u64; // stack - 0x50 | x0
  let mut v20: u64; // stack - 0x48
  
  if dat_1099e8100 != 0 { // branch-flip
    v10 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
    v15 = SUB128(v10,0);
    v8 = SUB124(v10,8);
  }
  else {
    v15 = dat_1099e80f0;
    v8 = dat_1099e80f8;
  }
  v13 = core::ptr::null_mut__;
  v14 = 0;
  v3._0_16_ = ZEXT816(8) << 0x40;
  __RINvNtCs5msrwDcjMdD_5watch8snapshot7channelINtNtNtCshxvaOLs88l5_5alloc11collections9vec_deque8VecDequeNtNtNtCsknDSj2gI8Pz_4gpui8profiler4hang22SerializedHangIncidentEECs8hsSsqM5tuH_9delta_app(&mut v2,v3);
  v3._0_16_ = v11._0_16_;
  v13 = v12;
  __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App10set_globalNtNtCs8hsSsqM5tuH_9delta_app14hang_detection19RecentHangIncidentsEBU_(a1,v3);
  __RNvMs_CskOgjqzHVcSf_14hang_telemetryNtB4_8Reporter3new(v3);
  v17 = 1;
  v18 = 0x109534b80;
  v16 = v8;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut u64;
  if v4 != core::ptr::null_mut__ { // branch-flip
    *v4 = 0;
    v4[1] = 8;
    v4[2] = 0;
    v4[3] = 0;
    v4[4] = v2;
    v19 = v4;
    v20 = 0x109506248;
    memcpy(&mut v2,v3,0x120);
    v9 = __RNvMCskOgjqzHVcSf_14hang_telemetryNtB2_13HangTelemetry5start(&mut v2,a1);
    v6 = SUB168(v9,8);
    if SUB168(v9,0) == 1 {
      v3._0_8_ = v6; // return-dupe
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_Delta_can_start_the_hang_monitordata_directory_is_not_absolute__current__,0x20,v3,0x109533818,0x109534bb0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,8) as *mut u64;
    if v4 != core::ptr::null_mut__ {
      *v4 = a0;
      __RNvMs_NtCsknDSj2gI8Pz_4gpui12subscriptionINtB4_13SubscriberSetuINtNtCshxvaOLs88l5_5alloc5boxed3BoxDG_INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTQL0_NtNtB6_3app3AppEEp6OutputINtNtB1I_3pin3PinIB10_DNtNtNtB1I_6future6future6Futurep6OutputuEL_EEEL_EE6insertCs8hsSsqM5tuH_9delta_app(v3,a1 + 0x3d8,v4,0x109554a50);
      v6 = v3._0_8_;
      v1 = v3._8_8_;
      v3._0_8_ = v13 as u64;
      *(&mut v13[2] as *mut u8) = 1;
      v7 = *v13;
      *v13 = v7 + -1;
      if v7 + -1 == 0 {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell4CellNtNtCsknDSj2gI8Pz_4gpui8platform17TextRenderingModeEE9drop_slowB1f_(v3);
      }
      __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(v6,v1);
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,8);
  v6 = v5;
  v3._0_8_ = v6;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_Delta_can_start_the_hang_monitordata_directory_is_not_absolute__current__,0x20,v3,0x109533818,0x109534bb0);
}
