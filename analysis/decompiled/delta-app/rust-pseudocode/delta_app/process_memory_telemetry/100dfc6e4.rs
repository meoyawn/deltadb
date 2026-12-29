// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::process_memory_telemetry::start
// Address: 0x100dfc6e4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app24process_memory_telemetry5start(mut a0: *mut ())
{
  let mut v1: i32; // stack - 0x68 | w1 | w22 | w25
  let mut v2: [u8; 16]; // q0 | stack - 0x168
  let mut v3: *mut i64; // stack - 0x160 | stack - 0x170 | x20 | x8
  let mut v4: u32; // stack - 0x74 | w0 | w20
  let mut v5: i64; // stack - 0x70 | x0 | x21
  let mut v6: [u8; 48]; // stack - 0xe8
  let mut v7: [u8; 56]; // stack - 0x128
  let mut v8: [*mut i64; 4]; // stack - 0x148 | x8
  let mut v9: i64; // tmp_ldxn | x8
  let mut v10: u64; // stack - 0x168 | x0 | x20 | x22 | x23
  let mut v11: i64; // stack - 0x70 | tmp_ldxn | x0 | x21 | x8 | x9
  let mut v12: *mut [u8; 16]; // x0 | x21
  let mut v13: *mut i64; // stack - 0x170 | x0 | x20 | x22
  let mut v14: *mut struct_154; // x0 | x20
  let mut v15: *mut struct_153; // x0 | x19
  let mut v16: u64; // x1
  let mut v17: [u8; 16]; // d0 | q0 | stack - 0x180
  let mut v18: [u8; 12]; // w1:x0
  let mut v19: [u8; 12]; // w1:x0
  let mut v20: u64; // stack - 0x168 | x22
  let mut v21: *mut i64; // stack - 0x160 | x8
  let mut v22: i32; // stack - 0xf0 | w8
  let mut v23: u64; // stack - 0xb8 | x26
  let mut v24: u32; // stack - 0x66 | stack - 0x68 | w1 | w22
  
  __RNvMs_NtNtCsjlhNuRGinmV_7sysinfo6common6systemNtB4_6System3new(&mut v3);
  __RNvMs_NtNtCsjlhNuRGinmV_7sysinfo6common6systemNtB4_6System24refresh_memory_specifics(&mut v3,1,0);
  v10 = __RNvNtCs82bWklYMk3w_3std7process2id();
  v24 = (v24._2_2_ as u32) << 0x10;
  v5 = 0x1000000;
  v4 = v10 as i32;
  __RNvMs_NtNtCsjlhNuRGinmV_7sysinfo6common6systemNtB4_6System27refresh_processes_specifics(&mut v3,&mut v4,1,1,&mut v5);
  v18 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
  v5 = SUB128(v18,0);
  v24 = SUB124(v18,8);
  v11 = __RNvMs_NtNtCsjlhNuRGinmV_7sysinfo6common6systemNtB4_6System7process(&mut v3,v10);
  if v11 != 0 { // branch-flip
    v16 = *((v11 + 0xf0) as *mut u64);
  }
  else {
    v16 = 0;
  }
  v19 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant11checked_sub(&mut v5,v16,0);
  v1 = SUB124(v18,8);
  v11 = SUB128(v18,0);
  if SUB124(v19,8) != -1 {
    v1 = SUB124(v19,8);
    v11 = SUB128(v19,0);
  }
  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtNtCsjlhNuRGinmV_7sysinfo6common6system3PidNtBR_7ProcessEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v6);
  if v22 != -2 { // branch-flip
    __RNvXs_NtNtNtNtCsjlhNuRGinmV_7sysinfo4unix5apple5macos6systemNtB4_20ProcessorCpuLoadInfoNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v7);
    v9 = *v8[0];
    *v8[0] = v9 + -1;
    LORelease();
    if v9 != 1 {
      /* kuna: unstructured goto to label_100dfc7cc */ panic!("kuna: unstructured goto to label_100dfc7cc");
    }
// label_100dfc9d8:
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtNtCsjlhNuRGinmV_7sysinfo4unix5apple3cpu7CpuDataE9drop_slowBO_(v8);
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCsjlhNuRGinmV_7sysinfo6common6system3CpuENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v3);
  }
  else {
    v9 = *v8[0];
    *v8[0] = v9 + -1;
    LORelease();
    if v9 == 1 {
      /* kuna: unstructured goto to label_100dfc9d8 */ panic!("kuna: unstructured goto to label_100dfc9d8");
    }
// label_100dfc7cc:
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCsjlhNuRGinmV_7sysinfo6common6system3CpuENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v3);
  }
  if v3 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v3 as i64 * 0x60,8);
  }
  v18 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xd0,0x10) as *mut [u8; 16];
  if v12 != core::ptr::null_mut__ { // branch-flip
    v17._8_8_ = 1;
    v17._0_8_ = 1;
    *v12 = v17._0_16_;
    v12[1][0] = 0;
    *(v12[2] as *mut u64) = 2;
    *(&mut v12[2][8] as *mut u64) = 0;
    *(v12[10] as *mut i64) = v11;
    *(&mut v12[10][8] as *mut i32) = v1;
    *(v12[0xb] as *mut u64) = v23;
    *(&mut v12[0xb][8] as *mut i32) = v10 as i32;
    *(v12[0xc] as *mut i64) = SUB128(v18,0);
    *(&mut v12[0xc][8] as *mut i32) = SUB124(v18,8);
    v11 = *(*v12 as *mut i64);
    *(*v12 as *mut i64) = v11 + 1;
    if v11 < 0 {
      (*(SoftwareBreakpoint(1,0x100dfca24) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v13 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,8) as *mut i64;
    if v13 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_100dfca08 */ panic!("kuna: unstructured goto to label_100dfca08");
    }
    *v13 = v12 as i64;
    __RNvMs_NtCsknDSj2gI8Pz_4gpui12subscriptionINtB4_13SubscriberSetuINtNtCshxvaOLs88l5_5alloc5boxed3BoxDG_INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTQL0_NtNtB6_3app3AppEEp6OutputINtNtB1I_3pin3PinIB10_DNtNtNtB1I_6future6future6Futurep6OutputuEL_EEEL_EE6insertCs8hsSsqM5tuH_9delta_app(&mut v3,a0 as i64 + 0x3d8,v13,0x109554ab0);
    v10 = v20;
    v13 = v3;
    v3 = v21;
    *(&mut v21[2] as *mut u8) = 1;
    v11 = *v21;
    *v21 = v11 + -1;
    if v11 + -1 == 0 {
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell4CellNtNtCsknDSj2gI8Pz_4gpui8platform17TextRenderingModeEE9drop_slowB1f_(&mut v3);
    }
    __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(v13,v10);
    v13 = *((a0 as i64 + 0x278) as *mut *mut i64);
    v11 = *v13;
    *v13 = v11 + 1;
    if v11 < 0 {
      (*(SoftwareBreakpoint(1,0x100dfca24) as *mut *const ()))();
      return;
    }
    v17._0_16_ = *((a0 as i64 + 0x280) as *mut [u8; 16]);
    v11 = **((a0 as i64 + 0x288) as *mut *mut i64);
    **((a0 as i64 + 0x288) as *mut *mut i64) = v11 + 1;
    if v11 < 0 {
      (*(SoftwareBreakpoint(1,0x100dfca24) as *mut *const ()))();
      return;
    }
    v10 = *((a0 as i64 + 0x290) as *mut u64);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut struct_154;
    if v14 != core::ptr::null_mut__ {
      (*v14).field_0x0 = v13;
      *&mut (*v14).field_0x8 = v17._0_16_;
      (*v14).field_0x18 = v10;
      (*v14).field_0x20 = v12;
      (*v14).field_0x38 = 0;
      __RNvMs_NtCshe69um9x0vu_9scheduler8executorNtB4_18BackgroundExecutor22schedule_with_priority(&mut v3,a0 as i64 + 0x278,2);
      v18 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v15 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x68,8) as *mut struct_153;
      if v15 == core::ptr::null_mut__ {
        __RNvNtCsjoeLmEi3xZd_10async_task5utils5abort(); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      (*v15).field_0x0 = 0x109525be8;
      (*v15).field_0x8 = 0x111;
      (*v15).field_0x10 = 0;
      (*v15).field_0x20 = 0;
      (*v15).field_0x28 = s_109560558;
      (*v15).field_0x30 = SUB128(v18,0);
      (*v15).field_0x38 = SUB124(v18,8);
      v2._8_8_ = v20;
      v2._0_8_ = v3 as u64;
      *(&mut (*v15).field_0x3c[4] as *mut [u8; 16]) = v2._0_16_;
      (*v15).field_0x50 = v21;
      (*v15).field_0x58 = v14 as *mut u64;
      (*v15).field_0x60 = 0x109560538;
      __RINvNtCsjoeLmEi3xZd_10async_task3raw8scheduleNCNvMs_NtCshe69um9x0vu_9scheduler8executorNtBO_18BackgroundExecutor22schedule_with_priority0NtBQ_12RunnableMetaECs8hsSsqM5tuH_9delta_app(v15,0);
      __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskzE6detachCs8hsSsqM5tuH_9delta_app(1,v15);
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0xd0);
// label_100dfca08:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,8);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40);
  (*(SoftwareBreakpoint(1,0x100dfca24) as *mut *const ()))();
  return;
}
