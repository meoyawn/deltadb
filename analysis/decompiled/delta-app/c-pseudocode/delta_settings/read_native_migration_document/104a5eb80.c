// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::read_native_migration_document
// Address: 0x104a5eb80; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCse8sEpx4w0MC_14delta_settings30read_native_migration_document(char (*a0)[16],long *a1) // return-dupe x3
{
  long v1; // x19
  char v2 [16]; // q1 | stack - 0x690 | stack - 0x698 | x1:x0
  char v3 [16]; // q0 | stack - 0x680 | stack - 0x688
  char v4 [16]; // q1 | stack - 0x100 | stack - 0xb0 | stack - 0xb8
  unsigned long v5; // stack - 0x648 | x21
  long v6; // stack - 0x88 | x25
  long v7; // stack - 0x3b8 | stack - 0x650 | x22 | x27 | x8
  unsigned long v8; // stack - 0x648 | stack - 0xd8 | x21 | x8
  long v9; // stack - 0x3b8 | x27
  long v10; // d0 | stack - 0x640 | x24
  char v11 [648]; // stack - 0x3a8
  long v12; // stack - 0x650 | stack - 0x698 | x8
  long v13; // stack - 0x88 | stack - 0x90 | x24 | x25
  unsigned long v14; // stack - 0x120 | stack - 0xd8 | x8
  char v15 [152]; // stack - 0x470
  long *v16 [3]; // stack - 0x3d0 | x8
  long v17; // stack - 0x640 | stack - 0xd0 | x0 | x24 | x8
  long v18; // stack - 0x640 | stack - 0x90 | tmp_ldxn | x24 | x8
  struct_12 *v19; // x0 | x24
  unsigned long v20; // x0 | x22
  unsigned long v21; // x0
  long v22; // stack - 0x650 | x1 | x22
  unsigned long v23; // x24
  unsigned long v24; // stack - 0x648 | stack - 0x690 | x0
  long v25; // d0 | stack - 0x640 | stack - 0x688
  unsigned long v26; // q0 | stack - 0x638 | stack - 0x680
  char v27 [16]; // d0 | q0 | q1 | stack - 0x630 | stack - 0x678
  char v28 [16]; // d1 | q0 | q1 | stack - 0x620 | stack - 0x668
  unsigned long v29; // stack - 0x610 | stack - 0x658 | x8 | x9
  unsigned long v30; // stack - 0x3b0 | stack - 0x648 | x0 | x21 | x24
  unsigned long v31; // q0 | stack - 0x638
  char v32 [16]; // q1 | stack - 0x630
  char v33 [16]; // q0 | stack - 0x620
  unsigned long v34; // stack - 0x610 | x9
  unsigned char v35; // stack - 0x3d8 | w8
  unsigned long v36; // stack - 0x3b0 | x24
  long v37; // stack - 0x118 | stack - 0xd0 | x0
  unsigned long v38; // d0 | stack - 0x110 | stack - 0xc8
  unsigned long v39; // q0 | stack - 0x108 | stack - 0xc0
  long v40; // stack - 0x98 | stack - 0xe0 | x9
  unsigned long v41; // d0 | stack - 0xc8
  unsigned long v42; // q0 | stack - 0xc0
  unsigned long v43; // stack - 0x648 | stack - 0xb8 | x21
  long v44; // stack - 0x640 | stack - 0xb0 | x24
  unsigned long v45; // stack - 0xa8
  long v46; // stack - 0xa0 | x0
  long v47; // stack - 0x98 | x1 | x9
  long v48; // stack - 0x80 | stack - 0x88 | x25 | x8
  long v49; // stack - 0x80 | x8
  unsigned long v50; // stack - 0x78
  long v51; // stack - 0x70 | stack - 0x88 | x25
  long v52; // stack - 0x68 | stack - 0x80 | x8
  
  v1 = a1[1];
  __RNvNvNtCs82bWklYMk3w_3std2fs14read_to_string5inner(&v7,v1,a1[2]);
  v5 = v30;
  v22 = v7;
  if (v7 == -1) {
    v23 = v30 & 3;
    if (2 <= v23) { // branch-flip
      if (v23 != 2) // branch-flip
        v20 = v30 >> 0x20;
      else {
        v20 = v30 >> 0x20;
        v20 = (**(void **)(__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8))(v20);
      }
    }
    else if (v23) // branch-flip
      v20 = *(unsigned char *)(v30 + 0x1f);
    else {
      v20 = *(unsigned char *)(v30 + 0x10);
    }
    if (v20 & 0xff) { // branch-flip
      v21 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECse8sEpx4w0MC_14delta_settings("the legacy settings document could not be read://custom provider base URL is invalid",0x2e);
      *(unsigned long *)*a0 = 0xfffffffffffffffe;
      *(unsigned long *)&(*a0)[8] = v21;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtB4_2io5error5ErrorECse8sEpx4w0MC_14delta_settings(v5);
      v22 = *a1;
      if (!v22)
        return;
    }
    else {
      if (2 <= v23 - 2 && v23) {
        v17 = v5 - 1;
        v8 = CONCAT71(SUB87(v8,1),3);
        __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&v17);
      }
      *(unsigned long *)*a0 = 0xffffffffffffffff;
      v22 = *a1;
      if (!v22)
        return;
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
  __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNtB4_5value5ValueECse8sEpx4w0MC_14delta_settings(&v7,&v8);
  if (v7 != -1) { // branch-flip
    v25 = v10;
    v26 = v31;
    memcpy(&v27,&v32,0x10);
    memcpy(&v28,&v33,0x10);
    v29 = v34;
    v12 = v7;
    v24 = v30;
    __RNvCse8sEpx4w0MC_14delta_settings15decode_settings(&v9,v5,v18);
    if (v9 != -1) { // branch-flip
      memcpy(&v10,v11,0x288);
      v7 = v9;
      v30 = v36;
      if (__RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into("versionnativeappearancefont_sizesend_message_with_modifierCompactionMethodsoftproviderDiffColorSchemegreen_redblue_orangeThreadContentWidthfullcustom",7,&v12)) {
label_104a5ed4c:
        *(unsigned long *)a0[2] = *(unsigned long *)v27;
        *(unsigned long *)&a0[2][8] = *(unsigned long *)&v27[8];
        *(unsigned long *)a0[3] = *(unsigned long *)v28;
        *(unsigned long *)&a0[3][8] = *(unsigned long *)&v28[8];
        *(unsigned long *)a0[4] = v29;
        *(unsigned long *)&v3[8] = v26;
        *(unsigned long *)v3 = v25;
        *(unsigned long *)&v2[8] = v24;
        *(unsigned long *)v2 = v12;
        *a0 = *(unsigned __int128 *)v2;
        a0[1] = *(unsigned __int128 *)v3;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings16PortableSettingsEBD_(&v7);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings14NativeSettingsEBD_(v15);
        if ((v35 != 0xff) && (0x19 <= v35)) {
          v18 = *v16[0];
          *v16[0] = v18 + -1;
          LORelease();
          if (v18 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v16);
          }
        }
        goto label_104a5eec4;
      }
      __RNvCse8sEpx4w0MC_14delta_settings15encode_settings(&v13,&v7);
      v6 = v48;
      v18 = v13;
      if (v13 != -1) { // branch-flip
        v52 = v49;
        v13 = v48;
        v48 = v49;
        v49 = 0;
        v50 = 0;
        v51 = v6;
        __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNtB4_5value5ValueECse8sEpx4w0MC_14delta_settings(&v8,&v13);
        if (v8 != 0xffffffffffffffff) {
          *(unsigned long *)&v4[8] = v44;
          *(unsigned long *)v4 = v43;
          v38 = v41;
          v39 = v42;
          v40 = v47;
          v14 = v8;
          v37 = v17;
          if (v18)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v18,1);
          v19 = (struct_12 *)(*dat_1099fcff8)();
          if (v19->field_0x10 != '\x01') { // branch-flip
            *(unsigned __int128 *)v2 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
            v47 = SUB168(*(unsigned __int128 *)v2,8);
            v46 = SUB168(*(unsigned __int128 *)v2,0);
            v19->field_0x8 = v47;
            v19->field_0x10 = 1;
          }
          else {
            v46 = v19->field_0x0;
            v47 = v19->field_0x8;
          }
          v19->field_0x0 = v46 + 1;
          v8 = 0;
          v17 = 8;
          v43 = SUB168(dat_109874ff8,8);
          v42 = SUB168(dat_109874ff8,0);
          v45 = SUB168(dat_109875008,8);
          v44 = SUB168(dat_109875008,0);
          v41 = 0;
          __RNvCse8sEpx4w0MC_14delta_settings22apply_settings_changes(&v12,&v8,&v14);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&v8);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&v14);
          goto label_104a5ed4c;
        }
        v21 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsiplOEWqr4uH_10serde_json5error5ErrorE4fromCse8sEpx4w0MC_14delta_settings(v17);
        *(unsigned long *)*a0 = 0xfffffffffffffffe;
        *(unsigned long *)&(*a0)[8] = v21;
        if (v18)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v18,1);
      }
      else {
        *(unsigned long *)*a0 = 0xfffffffffffffffe;
        *(long *)&(*a0)[8] = v48;
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings16PortableSettingsEBD_(&v7);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings14NativeSettingsEBD_(v15);
      if ((v35 != 0xff) && (0x19 <= v35)) {
        v18 = *v16[0];
        *v16[0] = v18 + -1;
        LORelease();
        if (v18 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v16);
        }
      }
    }
    else {
      v21 = __RNCNvCse8sEpx4w0MC_14delta_settings30read_native_migration_documents_0B3_(v36);
      *(unsigned long *)*a0 = 0xfffffffffffffffe;
      *(unsigned long *)&(*a0)[8] = v21;
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&v12);
  }
  else {
    v21 = __RNCNvCse8sEpx4w0MC_14delta_settings30read_native_migration_document0B3_(v30);
    *(unsigned long *)*a0 = 0xfffffffffffffffe;
    *(unsigned long *)&(*a0)[8] = v21;
  }
label_104a5eec4:
  if (v22)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v22,1);
  v22 = *a1;
  if (!v22)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v22,1);
  return;
}
