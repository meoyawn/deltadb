// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::sentry::native::set_crash_thread_tags
// Address: 0x10099a7c4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtNtCs8hsSsqM5tuH_9delta_app6sentry6native21set_crash_thread_tags(mut a0: *mut struct_37, mut a1: u64, mut a2: u64, mut a3: *mut *mut i64, mut a4: *mut *mut struct_37, mut a5: u64) // return-dupe x2
{
  let mut v1: [u8; 16]; // d0 | q0 | q1 | stack - 0x100 | stack - 0x90 | stack - 0x98 | stack - 0xf8
  let mut v2: [u8; 16]; // d0 | q0 | stack - 0x78 | stack - 0x80 | stack - 0xd8 | stack - 0xe0
  let mut v3: [u8; 16]; // q0
  let mut v4: [u8; 16]; // q0
  let mut v5: [u8; 16]; // q0
  let mut v6: *mut struct_37; // stack - 0x88 | x20 | x21 | x24 | x8
  let mut v7: struct_37; // d0 | q0 | stack - 0x100 | stack - 0xa0 | x22 | x25 | x3
  let mut v8: *mut *mut struct_37; // d0 | stack - 0xd0 | x20 | x27 | x8
  let mut v9: struct_37; // d1 | q1 | stack - 0xc0
  let mut v10: [u8; 9]; // stack - 0x69
  let mut v11: *mut u64; // stack - 0xc8 | x0 | x19 | x20
  let mut v12: *mut (); // x0
  let mut v13: *mut [u8; 16]; // x0 | x22
  let mut v14: *mut (); // x1
  let mut v15: u64; // x2 | x8
  let mut v16: *mut struct_37; // stack - 0x88 | x8
  let mut v17: *mut *mut i64; // tmp_ldxn | x8
  let mut v18: *mut i64; // x8
  let mut v19: u64; // x8
  let mut v20: i64; // tmp_ldxn | x8 | x9
  let mut v21: u64; // x9
  let mut v22: u64; // x9
  let mut v23: *mut u64; // x0 | x19 | x20
  let mut v24: *mut struct_37; // stack - 0x88 | x0 | x21
  let mut v25: *mut u64; // x22 | x24
  let mut v26: *mut *mut i64; // x23
  let mut v27: *mut struct_37; // stack - 0x88 | x24
  let mut v28: *mut struct_37; // stack - 0x88 | x1 | x20 | x23 | x25
  let mut v29: u64; // d0 | stack - 0x100 | stack - 0x98
  let mut v30: u64; // q0 | stack - 0x90 | stack - 0xf8
  let mut v31: [u8; 16]; // d0 | q0 | stack - 0x78 | stack - 0x80 | stack - 0xf0
  let mut v32: u64; // d0 | stack - 0x80 | stack - 0xe0
  let mut v33: u64; // q0 | stack - 0x78 | stack - 0xd8
  let mut v34: *mut u64; // q0 | stack - 0xc8 | x0 | x10 | x19 | x20 | x9
  let mut v35: struct_37; // q0 | stack - 0xb0 | x8
  let mut v36: u64; // q0 | stack - 0x90 | stack - 0xf8
  let mut v37: u64; // d0 | stack - 0x80
  let mut v38: u64; // q0 | stack - 0x78
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x78,8) as *mut u64;
  if v11 != core::ptr::null_mut__ { // branch-flip
    v23 = v11;
    if *(&mut (*a0).field_0x8 as *mut u8) != 0x2 {
      v8 = (*a0).field_0x0 as *mut *mut struct_37;
      v34 = (*a0).field_0x8 as u64;
      v9 = a0[1];
      v35 = a0[2];
      v24 = &mut v7;
      v7 = (ZEXT816(1) << 0x40) as struct_37;
      v36 = 0;
      v37 = 0x10953ca78;
      v38 = 0x60000020;
      v6 = v24;
      if __RNvXs4_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v8,&mut v6) == 0 {
        v30 = v36;
        v28 = v7.field_0x0 as *mut struct_37;
        v29 = v7.field_0x8;
        v7 = a0[2];
        v6 = core::ptr::null_mut__;
        v37 = 1;
        v38 = 0;
        v9.field_0x0 = 0x60000020 as *mut *mut i64;
        v34 = 0x10953ca78 as *mut u64;
        v8 = &mut v6;
        if __RNvXs8_NtCs3D23YHuNlAj_7deltadb7historyNtB5_9HistoryIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v7,&mut v8) == 0 {
          v31._8_8_ = v38;
          v31._0_8_ = v37;
          v27 = v6;
          /* kuna: unstructured goto to label_10099a908 */ panic!("kuna: unstructured goto to label_10099a908");
        }
      }
// label_10099accc:
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x10778ff38,0x37,v10,0x10953c378,0x10953caa8);
      /* kuna: unstructured goto to label_10099acf0 */ panic!("kuna: unstructured goto to label_10099acf0");
    }
    v28 = 0xffffffffffffffff as *mut struct_37;
    v27 = 0xffffffffffffffff as *mut struct_37;
// label_10099a908:
    if a1 & 1 != 0 { // branch-flip
      v7.field_0x8 = a4 as u64;
      v7.field_0x0 = a3;
      a4 = &mut v6;
      v6 = core::ptr::null_mut__;
      v37 = 1;
      v38 = 0;
      v9.field_0x0 = 0x60000020 as *mut *mut i64;
      v34 = 0x10953ca78 as *mut u64;
      v8 = a4;
      if __RNvXs1_NtCs5yj3heXl1W2_12delta_common15cloud_thread_idNtB5_13CloudThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v7,&mut v8) != 0 {
        /* kuna: unstructured goto to label_10099accc */ panic!("kuna: unstructured goto to label_10099accc");
      }
      v32 = v37;
      v33 = v38;
      v16 = v6;
    }
    else {
      v16 = 0xffffffffffffffff as *mut struct_37;
    }
    *v11 = 0x10778fb98;
    v11[1] = 0x17;
    a4 = &mut v11[2] as *mut *mut struct_37;
    *a4 = v28;
    v1._8_8_ = v30;
    v1._0_8_ = v29;
    *(&mut v11[3] as *mut [u8; 16]) = v1._0_16_;
    v11[5] = 0x10778fbaf;
    v11[6] = 0x1f;
    v11[7] = v27 as u64;
    v11[8] = v31._0_8_;
    v11[9] = v31._8_8_;
    v11[10] = 0x10778fbce;
    v11[0xb] = 0x15;
    v11[0xc] = v16 as u64;
    v2._8_8_ = v33;
    v2._0_8_ = v32;
    *(&mut v11[0xd] as *mut [u8; 16]) = v2._0_16_;
    v24 = __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App14default_globalNtNtNtCs8hsSsqM5tuH_9delta_app6sentry6native14CrashReportingEB10_(a5) as *mut struct_37;
    if ((*v24).field_0x0 != 0xffffffffffffffff as *mut *mut i64 && (v24[1].field_0x0 == 0x3 as *mut *mut i64)) {
      v25 = (*v24).field_0x8 as *mut u64;
      v15 = v25[1];
      if (v15 != v11[1] || (v14 = *v11 as *mut (), v12 = *v25 as *mut (), memcmp(v12,v14,v15) != 0)) {
        /* kuna: unstructured goto to label_10099a9ac */ panic!("kuna: unstructured goto to label_10099a9ac");
      }
      v28 = *a4;
      if (v25[2] != 0xffffffffffffffff && (v28 != 0xffffffffffffffff as *mut struct_37)) {
        v15 = v25[4];
        if (v15 == v11[4] && (v14 = v11[3] as *mut (), v12 = v25[3] as *mut (), memcmp(v12,v14,v15) == 0)) {
          /* kuna: unstructured goto to label_10099ac00 */ panic!("kuna: unstructured goto to label_10099ac00");
        }
        /* kuna: unstructured goto to label_10099a9ac */ panic!("kuna: unstructured goto to label_10099a9ac");
      }
      if v28 as u64 & v25[2] != 0xffffffffffffffff {
        /* kuna: unstructured goto to label_10099a9ac */ panic!("kuna: unstructured goto to label_10099a9ac");
      }
// label_10099ac00:
      v15 = v25[6];
      if (v15 != v11[6] || (v14 = v11[5] as *mut (), v12 = v25[5] as *mut (), memcmp(v12,v14,v15) != 0)) {
        /* kuna: unstructured goto to label_10099a9ac */ panic!("kuna: unstructured goto to label_10099a9ac");
      }
      if (v25[7] != 0xffffffffffffffff && (v11[7] != 0xffffffffffffffff)) {
        v15 = v25[9];
        if (v15 == v11[9] && (v14 = v11[8] as *mut (), v12 = v25[8] as *mut (), memcmp(v12,v14,v15) == 0)) {
          /* kuna: unstructured goto to label_10099ac68 */ panic!("kuna: unstructured goto to label_10099ac68");
        }
        /* kuna: unstructured goto to label_10099a9ac */ panic!("kuna: unstructured goto to label_10099a9ac");
      }
      if v11[7] & v25[7] != 0xffffffffffffffff {
        /* kuna: unstructured goto to label_10099a9ac */ panic!("kuna: unstructured goto to label_10099a9ac");
      }
// label_10099ac68:
      v15 = v25[0xb];
      if (v15 != v11[0xb] || (v14 = v11[10] as *mut (), v12 = v25[10] as *mut (), memcmp(v12,v14,v15) != 0)) {
        /* kuna: unstructured goto to label_10099a9ac */ panic!("kuna: unstructured goto to label_10099a9ac");
      }
      v15 = v25[0xc];
      v21 = v11[0xc];
      if (v15 != 0xffffffffffffffff && (v21 != 0xffffffffffffffff)) {
        v15 = v25[0xe];
        if (v15 == v11[0xe] && (v14 = v11[0xd] as *mut (), v12 = v25[0xd] as *mut (), memcmp(v12,v14,v15) == 0)) {
          /* kuna: unstructured goto to label_10099ab44 */ panic!("kuna: unstructured goto to label_10099ab44");
        }
        /* kuna: unstructured goto to label_10099a9ac */ panic!("kuna: unstructured goto to label_10099a9ac");
      }
      /* kuna: unstructured goto to label_10099acfc */ panic!("kuna: unstructured goto to label_10099acfc");
    }
  }
  else {
// label_10099acf0:
    v28 = SUB168(__RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x78),8);
    v15 = v19;
    v21 = v22;
// label_10099acfc:
    v11 = v23;
    if v21 & v15 == 0xffffffffffffffff {
      /* kuna: unstructured goto to label_10099ab44 */ panic!("kuna: unstructured goto to label_10099ab44");
    }
  }
// label_10099a9ac:
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v13 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x78,8) as *mut [u8; 16];
  if v13 != core::ptr::null_mut__ { // branch-flip
    v8 = *v11 as *mut *mut struct_37;
    v34 = v11[1] as u64;
    if v11[2] != -1 { // branch-flip
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v9,a4);
    }
    else {
      v9.field_0x0 = 0xffffffffffffffff as *mut *mut i64;
    }
    v3._8_8_ = v34 as u64;
    v3._0_8_ = v8 as u64;
    *v13 = v3._0_16_;
    *(&mut v13[1] as *mut struct_37) = v9;
    v20 = v11[7];
    *(v13[2] as *mut *mut *mut i64) = v35.field_0x0;
    v8 = v11[5] as *mut *mut struct_37;
    v34 = v11[6] as u64;
    if v20 != -1 { // branch-flip
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v9,&mut v11[7]);
    }
    else {
      v9.field_0x0 = 0xffffffffffffffff as *mut *mut i64;
    }
    v4._8_8_ = v34 as u64;
    v4._0_8_ = v8 as u64;
    *(&mut v13[2][8] as *mut [u8; 16]) = v4._0_16_;
    *(&mut v13[3][8] as *mut struct_37) = v9;
    v20 = v11[0xc];
    *(&mut v13[4][8] as *mut *mut *mut i64) = v35.field_0x0;
    v8 = v11[10] as *mut *mut struct_37;
    v34 = v11[0xb] as u64;
    if v20 != -1 { // branch-flip
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v9,&mut v11[0xc]);
    }
    else {
      v9.field_0x0 = 0xffffffffffffffff as *mut *mut i64;
    }
    v5._8_8_ = v34 as u64;
    v5._0_8_ = v8 as u64;
    v13[5] = v5._0_16_;
    *(v13[6] as *mut *mut *mut i64) = v9.field_0x0;
    *(&mut v13[6][8] as *mut u64) = v9.field_0x8;
    *(v13[7] as *mut *mut *mut i64) = v35.field_0x0;
    v17 = (*v24).field_0x0;
    if v17 != 0xffffffffffffffff as *mut *mut i64 {
      v26 = v24[1].field_0x0;
      if v26 != core::ptr::null_mut__ {
        v25 = ((*v24).field_0x8 + 0x18) as *mut u64;
        loop {
          if 1 <= (v25[-1] as i64) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v25,v25[-1],1);
          }
          v25 = &mut v25[5];
          v26 = (v26 as i64 + -1) as *mut *mut i64;
          if !(v26 != core::ptr::null_mut__) {
            break;
          }
        }
        v17 = (*v24).field_0x0;
      }
      if v17 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((*v24).field_0x8,v17 as i64 * 0x28,8);
      }
    }
    (*v24).field_0x0 = 0x3 as *mut *mut i64;
    (*v24).field_0x8 = v13 as u64;
    v24[1].field_0x0 = 0x3 as *mut *mut i64;
    v18 = v24[1].field_0x8 as *mut i64;
    if v18 == core::ptr::null_mut__ {
      v28 = *a4;
// label_10099ab44:
      if 1 <= (v28 as i64) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11[3],v28,1);
      }
      if 1 <= (v11[7] as i64) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11[8],v11[7],1);
      }
      if 1 <= (v11[0xc] as i64) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11[0xd],v11[0xc],1);
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,0x78,8);
      return;
    }
    v20 = *v18;
    *v18 = v20 + 1;
    if 0 <= v20 {
      v28 = v24[1].field_0x8 as *mut struct_37;
      v8 = 0x3 as *mut *mut struct_37;
      v9.field_0x0 = 0x3 as *mut *mut i64;
      v34 = v11;
      v6 = v28;
      __RINvCshsjn5NEHUWB_7crashes8set_tagsReINtNtCshxvaOLs88l5_5alloc3vec3VecTBx_INtNtCs8Mbv00yxnRz_4core6option6OptionNtNtBE_6string6StringEEEECs8hsSsqM5tuH_9delta_app(&mut v6,&mut v8);
      v17 = (*v28).field_0x0;
      (*v28).field_0x0 = (v17 as i64 + -1) as *mut *mut i64;
      LORelease();
      if v17 != 0x1 as *mut *mut i64 {
        return;
      }
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCsbsGshrb5f6t_10minidumper3ipc6client6ClientE9drop_slowCs8hsSsqM5tuH_9delta_app(&mut v6);
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x78);
  }
  (*(SoftwareBreakpoint(1,0x10099ad1c) as *mut *const ()))(); // jump-as-call
  return;
}
