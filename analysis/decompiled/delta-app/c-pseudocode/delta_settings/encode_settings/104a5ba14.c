// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::encode_settings
// Address: 0x104a5ba14; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCse8sEpx4w0MC_14delta_settings15encode_settings(char (*a0)[16],long a1)
{
  char v1 [16]; // q0
  unsigned long ****v2; // tmp
  char v3 [480]; // stack - 0x320
  char v4 [152]; // stack - 0x140
  unsigned long ****v5; // stack - 0xa0 | x1 | x8
  unsigned long ****v6; // stack - 0x88 | stack - 0xa0 | x1 | x8
  unsigned long v7; // stack - 0x60 | w8 | x8
  unsigned int v8 [2]; // stack - 0xa8
  char *v9; // stack - 0x98 | x0 | x20
  unsigned long v10; // x0
  unsigned long ***v11; // x20
  unsigned long ***v12; // x21
  unsigned long ***v13; // x22
  unsigned long **v14; // x23
  unsigned long ***v15; // x25
  char *v16; // stack - 0x98 | x0 | x20 | x8
  unsigned long v17; // stack - 0x78 | stack - 0x90 | x8 | x9
  char *v18; // stack - 0x80 | stack - 0x98 | x0
  char v19 [16]; // q0 | ram 0x106fe7120 | stack - 0x78 | stack - 0x90 | x9
  char v20; // stack - 0x68
  unsigned long ****v21; // stack - 0x58 | x22 | x8
  
  __RNvXs3X_Cse8sEpx4w0MC_14delta_settingsNtB6_16PortableSettingsNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v3,a1);
  __RNvXs4F_Cse8sEpx4w0MC_14delta_settingsNtB6_14NativeSettingsNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v4,a1 + 0x1e0);
  v8[0] = 1;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v16 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1);
  if (!v16)
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  v5 = (unsigned long ****)0x80;
  v6 = (unsigned long ****)&v5;
  v18 = "  AppearanceModesystemlightdark";
  memcpy(&v19,&dat_106fe7120,0x10);
  v20 = 0;
  *v16 = '{';
  v17 = 1;
  v7 = (unsigned long ****)CONCAT62(SUB86(v7,2),0x100);
  v21 = (unsigned long ****)&v6;
  v9 = (char *)__RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_15PrettyFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryemECse8sEpx4w0MC_14delta_settings(&v7,"versionnativeappearancefont_sizesend_message_with_modifierCompactionMethodsoftproviderDiffColorSchemegreen_redblue_orangeThreadContentWidthfullcustom",7,v8);
  if (v9) { // branch-flip
label_104a5bc54:
    if (v5)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v5,1);
label_104a5bc74:
    v5 = (unsigned long ****)0xffffffffffffffff;
    v16 = v9;
  }
  else {
    if ((unsigned long)v7 & 1) {
label_104a5bc50:
      v9 = (char *)__RNvNtCsiplOEWqr4uH_10serde_json3ser17invalid_raw_value();
      goto label_104a5bc54;
    }
    v9 = (char *)__RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_15PrettyFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryeNtCse8sEpx4w0MC_14delta_settings16PortableSettingsEB2O_(&v7,"portable",8,v3);
    if (v9) goto label_104a5bc54;
    if ((unsigned long)v7 & 1) goto label_104a5bc50;
    v9 = (char *)__RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_15PrettyFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryeNtCse8sEpx4w0MC_14delta_settings14NativeSettingsEB2O_(&v7,"nativeappearancefont_sizesend_message_with_modifierCompactionMethodsoftproviderDiffColorSchemegreen_redblue_orangeThreadContentWidthfullcustom",6,v4);
    if (v9) goto label_104a5bc54;
    v2 = (unsigned long ****)v21;
    if ((!((unsigned long)v7 & 1)) && (((char *)&v7)[1])) {
      v11 = *(unsigned long ****)v21;
      v15 = (unsigned long ***)((long)((unsigned long ****)v21)[3] + -1);
      ((unsigned long ****)v21)[3] = v15;
      if ((((char *)v21)[0x20] == '\x01') && ((__RNvMs1_NtCshxvaOLs88l5_5alloc3vecINtB5_3VechE17extend_from_sliceCse8sEpx4w0MC_14delta_settings(v11,"\n}",1), v15 && (v12 = v2[2], v12)))) {
        v13 = v2[1];
        v14 = v11[2];
        do {
          if ((unsigned long ***)((long)*v11 - (long)v14) < v12) {
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECse8sEpx4w0MC_14delta_settings(v11,v14,v12,1,1);
            v14 = v11[2];
          }
          memcpy((void *)((long)v11[1] + (long)v14),v13,(unsigned long)v12);
          v14 = (unsigned long **)((long)v14 + (long)v12);
          v11[2] = v14;
          v15 = (unsigned long ***)((long)v15 + -1);
        } while (v15);
      }
      __RNvMs1_NtCshxvaOLs88l5_5alloc3vecINtB5_3VechE17extend_from_sliceCse8sEpx4w0MC_14delta_settings(v11,"}",1);
    }
    v9 = v16;
    if (v5 == (unsigned long ****)0xffffffffffffffff) goto label_104a5bc74;
    v6 = v5;
    v18 = v16;
    *(unsigned long *)v19 = v17;
    v7 = (unsigned long ****)&v6;
    v21 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v5,0x10935a902,&v7);
    if (v6)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,v6,1);
    if (v5 != (unsigned long ****)0xffffffffffffffff) {
      *(unsigned long *)&v1[8] = (unsigned long)v16;
      *(unsigned long *)v1 = (unsigned long)v5;
      *a0 = *(unsigned __int128 *)v1;
      *(unsigned long *)a0[1] = v17;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings16PortableSettingsEBD_(v3); // return-dupe
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings14NativeSettingsEBD_(v4);
      return;
    }
    v9 = v16;
  }
  v10 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtCsiplOEWqr4uH_10serde_json5error5ErrorNtB3_8StdError11ext_contextReECse8sEpx4w0MC_14delta_settings(v9,"serializing settingsIBM Plex Sanssettings persistence is unavailable",0x14);
  *(unsigned long *)*a0 = 0xffffffffffffffff;
  *(unsigned long *)&(*a0)[8] = v10;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings16PortableSettingsEBD_(v3);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings14NativeSettingsEBD_(v4);
  return;
}
