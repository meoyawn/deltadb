// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::read_native_migration_document
// Address: 0x104a5eb80; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings30read_native_migration_document(mut a0: *mut [u8; 16], mut a1: *mut i64) // return-dupe x3
{
  let mut v1: i64; // x19
  let mut v2: [u8; 16]; // q1 | stack - 0x690 | stack - 0x698 | x1:x0
  let mut v3: [u8; 16]; // q0 | stack - 0x680 | stack - 0x688
  let mut v4: [u8; 16]; // q1 | stack - 0x100 | stack - 0xb0 | stack - 0xb8
  let mut v5: u64; // stack - 0x648 | x21
  let mut v6: i64; // stack - 0x88 | x25
  let mut v7: i64; // stack - 0x3b8 | stack - 0x650 | x22 | x27 | x8
  let mut v8: u64; // stack - 0x648 | stack - 0xd8 | x21 | x8
  let mut v9: i64; // stack - 0x3b8 | x27
  let mut v10: i64; // d0 | stack - 0x640 | x24
  let mut v11: [u8; 648]; // stack - 0x3a8
  let mut v12: i64; // stack - 0x650 | stack - 0x698 | x8
  let mut v13: i64; // stack - 0x88 | stack - 0x90 | x24 | x25
  let mut v14: u64; // stack - 0x120 | stack - 0xd8 | x8
  let mut v15: [u8; 152]; // stack - 0x470
  let mut v16: [*mut i64; 3]; // stack - 0x3d0 | x8
  let mut v17: i64; // stack - 0x640 | stack - 0xd0 | x0 | x24 | x8
  let mut v18: i64; // stack - 0x640 | stack - 0x90 | tmp_ldxn | x24 | x8
  let mut v19: *mut struct_12; // x0 | x24
  let mut v20: u64; // x0 | x22
  let mut v21: u64; // x0
  let mut v22: i64; // stack - 0x650 | x1 | x22
  let mut v23: u64; // x24
  let mut v24: u64; // stack - 0x648 | stack - 0x690 | x0
  let mut v25: i64; // d0 | stack - 0x640 | stack - 0x688
  let mut v26: u64; // q0 | stack - 0x638 | stack - 0x680
  let mut v27: [u8; 16]; // d0 | q0 | q1 | stack - 0x630 | stack - 0x678
  let mut v28: [u8; 16]; // d1 | q0 | q1 | stack - 0x620 | stack - 0x668
  let mut v29: u64; // stack - 0x610 | stack - 0x658 | x8 | x9
  let mut v30: u64; // stack - 0x3b0 | stack - 0x648 | x0 | x21 | x24
  let mut v31: u64; // q0 | stack - 0x638
  let mut v32: [u8; 16]; // q1 | stack - 0x630
  let mut v33: [u8; 16]; // q0 | stack - 0x620
  let mut v34: u64; // stack - 0x610 | x9
  let mut v35: u8; // stack - 0x3d8 | w8
  let mut v36: u64; // stack - 0x3b0 | x24
  let mut v37: i64; // stack - 0x118 | stack - 0xd0 | x0
  let mut v38: u64; // d0 | stack - 0x110 | stack - 0xc8
  let mut v39: u64; // q0 | stack - 0x108 | stack - 0xc0
  let mut v40: i64; // stack - 0x98 | stack - 0xe0 | x9
  let mut v41: u64; // d0 | stack - 0xc8
  let mut v42: u64; // q0 | stack - 0xc0
  let mut v43: u64; // stack - 0x648 | stack - 0xb8 | x21
  let mut v44: i64; // stack - 0x640 | stack - 0xb0 | x24
  let mut v45: u64; // stack - 0xa8
  let mut v46: i64; // stack - 0xa0 | x0
  let mut v47: i64; // stack - 0x98 | x1 | x9
  let mut v48: i64; // stack - 0x80 | stack - 0x88 | x25 | x8
  let mut v49: i64; // stack - 0x80 | x8
  let mut v50: u64; // stack - 0x78
  let mut v51: i64; // stack - 0x70 | stack - 0x88 | x25
  let mut v52: i64; // stack - 0x68 | stack - 0x80 | x8
  
  v1 = a1[1];
  __RNvNvNtCs82bWklYMk3w_3std2fs14read_to_string5inner(&mut v7,v1,a1[2]);
  v5 = v30;
  v22 = v7;
  if v7 == -1 {
    v23 = v30 & 3;
    if 2 <= v23 { // branch-flip
      if v23 != 2 { // branch-flip
        v20 = v30 >> 0x20;
      }
      else {
        v20 = v30 >> 0x20;
        v20 = (**((__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8) as *mut *mut *const ()))(v20);
      }
    }
    else if v23 != 0 { // branch-flip
      v20 = *((v30 + 0x1f) as *mut u8) as u64;
    }
    else {
      v20 = *((v30 + 0x10) as *mut u8) as u64;
    }
    if v20 & 0xff != 0 { // branch-flip
      v21 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECse8sEpx4w0MC_14delta_settings(_the_legacy_settings_document_could_not_be_read___custom_provider_base_URL_is_invalid_,0x2e);
      *(*a0 as *mut u64) = 0xfffffffffffffffe;
      *(&mut (*a0)[8] as *mut u64) = v21;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtB4_2io5error5ErrorECse8sEpx4w0MC_14delta_settings(v5);
      v22 = *a1;
      if v22 == 0 {
        return;
      }
    }
    else {
      if 2 <= v23 - 2 && v23 != 0 {
        v17 = v5 - 1;
        v8 = CONCAT71(v8._1_7_,3);
        __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v17);
      }
      *(*a0 as *mut u64) = 0xffffffffffffffff;
      v22 = *a1;
      if v22 == 0 {
        return;
      }
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v22,1); // return-dupe
    return;
  }
  v18 = v10;
  v8 = v30;
  v17 = v10;
  v41 = 0;
  v42 = 0;
  v43 = v30;
  v44 = v10;
  __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNtB4_5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v7,&mut v8);
  if v7 != -1 { // branch-flip
    v25 = v10;
    v26 = v31;
    v27._0_16_ = v32._0_16_;
    v28._0_16_ = v33._0_16_;
    v29 = v34;
    v12 = v7;
    v24 = v30;
    __RNvCse8sEpx4w0MC_14delta_settings15decode_settings(&mut v9,v5,v18);
    if v9 != -1 { // branch-flip
      memcpy(&mut v10,v11,0x288);
      v7 = v9;
      v30 = v36;
      if __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(_versionnativeappearancefont_sizesend_message_with_modifierCompactionMethodsoftproviderDiffColorSchemegreen_redblue_orangeThreadContentWidthfullcustom_,7,&mut v12) != 0 {
// label_104a5ed4c:
        *(a0[2] as *mut u64) = v27._0_8_;
        *(&mut a0[2][8] as *mut u64) = v27._8_8_;
        *(a0[3] as *mut u64) = v28._0_8_;
        *(&mut a0[3][8] as *mut u64) = v28._8_8_;
        *(a0[4] as *mut u64) = v29;
        v3._8_8_ = v26;
        v3._0_8_ = v25;
        v2._8_8_ = v24;
        v2._0_8_ = v12;
        *a0 = v2._0_16_;
        a0[1] = v3._0_16_;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings16PortableSettingsEBD_(&mut v7);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings14NativeSettingsEBD_(v15);
        if (v35 != 0xff && (0x19 <= v35)) {
          v18 = *v16[0];
          *v16[0] = v18 + -1;
          LORelease();
          if v18 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v16);
          }
        }
        /* kuna: unstructured goto to label_104a5eec4 */ panic!("kuna: unstructured goto to label_104a5eec4");
      }
      __RNvCse8sEpx4w0MC_14delta_settings15encode_settings(&mut v13,&mut v7);
      v6 = v48;
      v18 = v13;
      if v13 != -1 { // branch-flip
        v52 = v49;
        v13 = v48;
        v48 = v49;
        v49 = 0;
        v50 = 0;
        v51 = v6;
        __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNtB4_5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v8,&mut v13);
        if v8 != 0xffffffffffffffff {
          v4._8_8_ = v44;
          v4._0_8_ = v43;
          v38 = v41;
          v39 = v42;
          v40 = v47;
          v14 = v8;
          v37 = v17;
          if v18 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v18,1);
          }
          v19 = (*dat_1099fcff8)() as *mut struct_12;
          if (*v19).field_0x10 != 0x1 { // branch-flip
            v2._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
            v47 = SUB168(v2._0_16_,8);
            v46 = SUB168(v2._0_16_,0);
            (*v19).field_0x8 = v47;
            (*v19).field_0x10 = 1;
          }
          else {
            v46 = (*v19).field_0x0;
            v47 = (*v19).field_0x8;
          }
          (*v19).field_0x0 = v46 + 1;
          v8 = 0;
          v17 = 8;
          v43 = SUB168(dat_109874ff8,8);
          v42 = SUB168(dat_109874ff8,0);
          v45 = SUB168(dat_109875008,8);
          v44 = SUB168(dat_109875008,0);
          v41 = 0;
          __RNvCse8sEpx4w0MC_14delta_settings22apply_settings_changes(&mut v12,&mut v8,&mut v14);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v8);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v14);
          /* kuna: unstructured goto to label_104a5ed4c */ panic!("kuna: unstructured goto to label_104a5ed4c");
        }
        v21 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsiplOEWqr4uH_10serde_json5error5ErrorE4fromCse8sEpx4w0MC_14delta_settings(v17);
        *(*a0 as *mut u64) = 0xfffffffffffffffe;
        *(&mut (*a0)[8] as *mut u64) = v21;
        if v18 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v18,1);
        }
      }
      else {
        *(*a0 as *mut u64) = 0xfffffffffffffffe;
        *(&mut (*a0)[8] as *mut i64) = v48;
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings16PortableSettingsEBD_(&mut v7);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings14NativeSettingsEBD_(v15);
      if (v35 != 0xff && (0x19 <= v35)) {
        v18 = *v16[0];
        *v16[0] = v18 + -1;
        LORelease();
        if v18 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v16);
        }
      }
    }
    else {
      v21 = __RNCNvCse8sEpx4w0MC_14delta_settings30read_native_migration_documents_0B3_(v36);
      *(*a0 as *mut u64) = 0xfffffffffffffffe;
      *(&mut (*a0)[8] as *mut u64) = v21;
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v12);
  }
  else {
    v21 = __RNCNvCse8sEpx4w0MC_14delta_settings30read_native_migration_document0B3_(v30);
    *(*a0 as *mut u64) = 0xfffffffffffffffe;
    *(&mut (*a0)[8] as *mut u64) = v21;
  }
// label_104a5eec4:
  if v22 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v22,1);
  }
  v22 = *a1;
  if v22 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v22,1);
  return;
}
