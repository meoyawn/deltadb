// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::encode_settings
// Address: 0x104a5ba14; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings15encode_settings(mut a0: *mut [u8; 16], mut a1: i64)
{
  let mut v1: [u8; 16]; // q0
  let mut v2: *mut *mut *mut *mut u64; // tmp
  let mut v3: [u8; 480]; // stack - 0x320
  let mut v4: [u8; 152]; // stack - 0x140
  let mut v5: *mut *mut *mut *mut u64; // stack - 0xa0 | x1 | x8
  let mut v6: *mut *mut *mut *mut u64; // stack - 0x88 | stack - 0xa0 | x1 | x8
  let mut v7: u64; // stack - 0x60 | w8 | x8
  let mut v8: [u32; 2]; // stack - 0xa8
  let mut v9: *mut u8; // stack - 0x98 | x0 | x20
  let mut v10: u64; // x0
  let mut v11: *mut *mut *mut u64; // x20
  let mut v12: *mut *mut *mut u64; // x21
  let mut v13: *mut *mut *mut u64; // x22
  let mut v14: *mut *mut u64; // x23
  let mut v15: *mut *mut *mut u64; // x25
  let mut v16: *mut u8; // stack - 0x98 | x0 | x20 | x8
  let mut v17: u64; // stack - 0x78 | stack - 0x90 | x8 | x9
  let mut v18: *mut u8; // stack - 0x80 | stack - 0x98 | x0
  let mut v19: [u8; 16]; // q0 | ram 0x106fe7120 | stack - 0x78 | stack - 0x90 | x9
  let mut v20: u8; // stack - 0x68
  let mut v21: *mut *mut *mut *mut u64; // stack - 0x58 | x22 | x8
  
  __RNvXs3X_Cse8sEpx4w0MC_14delta_settingsNtB6_16PortableSettingsNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v3,a1);
  __RNvXs4F_Cse8sEpx4w0MC_14delta_settingsNtB6_14NativeSettingsNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v4,a1 + 0x1e0);
  v8[0] = 1;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1) as *mut u8;
  if v16 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v5 = 0x80 as *mut *mut *mut *mut u64;
  v6 = &mut v5 as *mut *mut *mut *mut u64;
  v18 = ___AppearanceModesystemlightdark_;
  v19._0_16_ = dat_106fe7120;
  v20 = 0;
  *v16 = b'{';
  v17 = 1;
  v7 = CONCAT62(v7._2_6_,0x100) as *mut *mut *mut *mut u64;
  v21 = &mut v6 as *mut *mut *mut *mut u64;
  v9 = __RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_15PrettyFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryemECse8sEpx4w0MC_14delta_settings(&mut v7,_versionnativeappearancefont_sizesend_message_with_modifierCompactionMethodsoftproviderDiffColorSchemegreen_redblue_orangeThreadContentWidthfullcustom_,7,v8) as *mut u8;
  if v9 != core::ptr::null_mut__ { // branch-flip
// label_104a5bc54:
    if v5 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v5,1);
    }
// label_104a5bc74:
    v5 = 0xffffffffffffffff as *mut *mut *mut *mut u64;
    v16 = v9;
  }
  else {
    if v7 as u64 & 1 != 0 {
// label_104a5bc50:
      v9 = __RNvNtCsiplOEWqr4uH_10serde_json3ser17invalid_raw_value() as *mut u8;
      /* kuna: unstructured goto to label_104a5bc54 */ panic!("kuna: unstructured goto to label_104a5bc54");
    }
    v9 = __RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_15PrettyFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryeNtCse8sEpx4w0MC_14delta_settings16PortableSettingsEB2O_(&mut v7,_portable_,8,v3) as *mut u8;
    if v9 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_104a5bc54 */ panic!("kuna: unstructured goto to label_104a5bc54");
    }
    if v7 as u64 & 1 != 0 {
      /* kuna: unstructured goto to label_104a5bc50 */ panic!("kuna: unstructured goto to label_104a5bc50");
    }
    v9 = __RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_15PrettyFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryeNtCse8sEpx4w0MC_14delta_settings14NativeSettingsEB2O_(&mut v7,_nativeappearancefont_sizesend_message_with_modifierCompactionMethodsoftproviderDiffColorSchemegreen_redblue_orangeThreadContentWidthfullcustom_,6,v4) as *mut u8;
    if v9 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_104a5bc54 */ panic!("kuna: unstructured goto to label_104a5bc54");
    }
    v2 = v21 as *mut *mut *mut *mut u64;
    if (v7 as u64 & 1 == 0 && (v7._1_1_ != b'\0')) {
      v11 = *(v21 as *mut *mut *mut *mut u64);
      v15 = (*((v21 as i64 + 0x18) as *mut *mut *mut *mut u64) as i64 + -1) as *mut *mut *mut u64;
      *((v21 as i64 + 0x18) as *mut *mut *mut *mut u64) = v15;
      if (*((v21 as i64 + 0x20) as *mut u8) == 0x1 && ((__RNvMs1_NtCshxvaOLs88l5_5alloc3vecINtB5_3VechE17extend_from_sliceCse8sEpx4w0MC_14delta_settings(v11,__n__,1), v15 != core::ptr::null_mut__ && (v12 = v2[2], v12 != core::ptr::null_mut__)))) {
        v13 = v2[1];
        v14 = v11[2];
        loop {
          if ((*v11 as i64 - v14 as i64) as *mut *mut *mut u64) < v12 {
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECse8sEpx4w0MC_14delta_settings(v11,v14,v12,1,1);
            v14 = v11[2];
          }
          memcpy((v11[1] as i64 + v14 as i64) as *mut (),v13,v12 as u64);
          v14 = (v14 as i64 + v12 as i64) as *mut *mut u64;
          v11[2] = v14;
          v15 = (v15 as i64 + -1) as *mut *mut *mut u64;
          if !(v15 != core::ptr::null_mut__) {
            break;
          }
        }
      }
      __RNvMs1_NtCshxvaOLs88l5_5alloc3vecINtB5_3VechE17extend_from_sliceCse8sEpx4w0MC_14delta_settings(v11,___,1);
    }
    v9 = v16;
    if v5 == 0xffffffffffffffff as *mut *mut *mut *mut u64 {
      /* kuna: unstructured goto to label_104a5bc74 */ panic!("kuna: unstructured goto to label_104a5bc74");
    }
    v6 = v5;
    v18 = v16;
    v19._0_8_ = v17;
    v7 = &mut v6 as *mut *mut *mut *mut u64;
    v21 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v5,0x10935a902,&mut v7);
    if v6 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,v6,1);
    }
    if v5 != 0xffffffffffffffff as *mut *mut *mut *mut u64 {
      v1._8_8_ = v16 as u64;
      v1._0_8_ = v5 as u64;
      *a0 = v1._0_16_;
      *(a0[1] as *mut u64) = v17;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings16PortableSettingsEBD_(v3); // return-dupe
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings14NativeSettingsEBD_(v4);
      return;
    }
    v9 = v16;
  }
  v10 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtCsiplOEWqr4uH_10serde_json5error5ErrorNtB3_8StdError11ext_contextReECse8sEpx4w0MC_14delta_settings(v9,_serializing_settingsIBM_Plex_Sanssettings_persistence_is_unavailable_,0x14);
  *(*a0 as *mut u64) = 0xffffffffffffffff;
  *(&mut (*a0)[8] as *mut u64) = v10;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings16PortableSettingsEBD_(v3);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings14NativeSettingsEBD_(v4);
  return;
}
