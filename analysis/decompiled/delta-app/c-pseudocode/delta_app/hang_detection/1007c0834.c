// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::hang_detection::start
// Address: 0x1007c0834; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs8hsSsqM5tuH_9delta_app14hang_detection5start(unsigned long a0,long a1)
{
  undefined8 v1; // stack - 0x158 | x20
  unsigned long v2; // stack - 0x280 | x23
  char v3 [16]; // q0 | stack - 0x158 | stack - 0x160 | stack - 0x278 | x1 | x19 | x20
  unsigned long *v4; // x0
  unsigned long v5; // x1
  undefined8 v6; // stack - 0x160 | x1 | x19
  long v7; // x9
  unsigned int v8; // ram 0x1099e80f8 | stack - 0x68 | w1 | w22
  unsigned __int128 v9; // x1:x0
  char v10 [12]; // w1:x0
  char v11 [16]; // q0 | stack - 0x278
  long *v12; // stack - 0x268 | x8
  long *v13; // stack - 0x150 | stack - 0x160 | stack - 0x268 | x8
  unsigned long v14; // stack - 0x148
  unsigned long v15; // ram 0x1099e80f0 | stack - 0x70 | x0 | x21
  unsigned int v16; // ram 0x1099e80f8 | stack - 0x68 | w1 | w22
  unsigned long v17; // stack - 0x60
  unsigned long v18; // stack - 0x58
  unsigned long *v19; // stack - 0x50 | x0
  unsigned long v20; // stack - 0x48
  
  if (dat_1099e8100) { // branch-flip
    v10 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
    v15 = SUB128(v10,0);
    v8 = SUB124(v10,8);
  }
  else {
    v15 = dat_1099e80f0;
    v8 = dat_1099e80f8;
  }
  v13 = NULL;
  v14 = 0;
  *(unsigned __int128 *)v3 = ZEXT816(8) << 0x40;
  __RINvNtCs5msrwDcjMdD_5watch8snapshot7channelINtNtNtCshxvaOLs88l5_5alloc11collections9vec_deque8VecDequeNtNtNtCsknDSj2gI8Pz_4gpui8profiler4hang22SerializedHangIncidentEECs8hsSsqM5tuH_9delta_app(&v2,v3);
  memcpy(&v3,&v11,0x10);
  v13 = v12;
  __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App10set_globalNtNtCs8hsSsqM5tuH_9delta_app14hang_detection19RecentHangIncidentsEBU_(a1,v3);
  __RNvMs_CskOgjqzHVcSf_14hang_telemetryNtB4_8Reporter3new(v3);
  v17 = 1;
  v18 = 0x109534b80;
  v16 = v8;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v4 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8);
  if (v4) { // branch-flip
    *v4 = 0;
    v4[1] = 8;
    v4[2] = 0;
    v4[3] = 0;
    v4[4] = v2;
    v19 = v4;
    v20 = 0x109506248;
    memcpy(&v2,v3,0x120);
    v9 = __RNvMCskOgjqzHVcSf_14hang_telemetryNtB2_13HangTelemetry5start(&v2,a1);
    v6 = SUB168(v9,8);
    if (SUB168(v9,0) == 1) {
      *(unsigned long *)v3 = v6; // return-dupe
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("Delta can start the hang monitordata directory is not absolute (current)",0x20,v3,0x109533818,0x109534bb0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v4 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,8);
    if (v4) {
      *v4 = a0;
      __RNvMs_NtCsknDSj2gI8Pz_4gpui12subscriptionINtB4_13SubscriberSetuINtNtCshxvaOLs88l5_5alloc5boxed3BoxDG_INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTQL0_NtNtB6_3app3AppEEp6OutputINtNtB1I_3pin3PinIB10_DNtNtNtB1I_6future6future6Futurep6OutputuEL_EEEL_EE6insertCs8hsSsqM5tuH_9delta_app(v3,a1 + 0x3d8,v4,0x109554a50);
      v6 = *(unsigned long *)v3;
      v1 = *(unsigned long *)&v3[8];
      *(unsigned long *)v3 = (unsigned long)v13;
      *(char *)&v13[2] = 1;
      v7 = *v13;
      *v13 = v7 + -1;
      if (!(v7 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell4CellNtNtCsknDSj2gI8Pz_4gpui8platform17TextRenderingModeEE9drop_slowB1f_(v3);
      __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(v6,v1);
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,8);
  v6 = v5;
  *(unsigned long *)v3 = v6;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("Delta can start the hang monitordata directory is not absolute (current)",0x20,v3,0x109533818,0x109534bb0);
}
