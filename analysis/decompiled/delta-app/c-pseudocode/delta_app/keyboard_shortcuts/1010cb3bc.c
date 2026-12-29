// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::keyboard_shortcuts::render_shortcut_row
// Address: 0x1010cb3bc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs8hsSsqM5tuH_9delta_app18keyboard_shortcuts19render_shortcut_row(long *a0,unsigned long a1,unsigned long a2,unsigned long a3,unsigned long a4,unsigned long a5,unsigned long a6) // return-dupe x3
{
  unsigned int v1; // w8
  unsigned long v2; // stack - 0x2198 | x27
  int v3; // tmp
  long v4; // stack - 0x2168 | x8
  long v5; // d0 | stack - 0x2118 | stack - 0xba0 | x9
  char v6 [24]; // stack - 0x2108
  long *v7; // d0 | ram 0x10956fc90 | stack - 0x2150 | x21 | x22 | x9
  char v8 [144]; // stack - 0x20f0
  char v9 [24]; // stack - 0x1b50
  char v10 [16]; // q0 | stack - 0x1600 | stack - 0x98 | x8
  long *v11; // stack - 0x2120 | x8
  char v12 [16]; // q0 | stack - 0x98
  char v13 [120]; // stack - 0xb70
  long *v14; // stack - 0x2120 | stack - 0xb90 | x8
  long *v15 [159]; // stack - 0xaf8 | x8
  long *v16; // stack - 0x1b30 | stack - 0x2160 | x19 | x21
  char v17 [112]; // stack - 0x10d0
  char v18 [24]; // stack - 0x600
  char v19 [104]; // stack - 0x1138
  char v20 [1016]; // stack - 0x5e0
  char v21 [104]; // stack - 0x118
  char v22 [104]; // stack - 0x1668
  struct_12 *v23; // x0 | x21
  unsigned long *v24; // stack - 0x15f8 | stack - 0xb78 | x0 | x19 | x26
  unsigned long v25; // stack - 0x15f0 | x1 | x24 | x26 | x28 | x8
  char (*v26)[16]; // x8 | x9
  long v27; // q0 | stack - 0x1600 | stack - 0x2148 | x19 | x8
  long v28; // d0 | q1 | stack - 0x2138 | tmp_ldxn | x0 | x1 | x20 | x25 | x8 | x9
  long *v29; // stack - 0x1b28 | stack - 0x2150 | stack - 0x21a0 | x10 | x19 | x21 | x22 | x8
  unsigned long v30; // x19
  bool v31; // w20
  long *v32; // stack - 0x1b28 | stack - 0x2110 | stack - 0x2160 | x19 | x20 | x21 | x22 | x9
  long *v33; // stack - 0x1b28 | stack - 0x2160 | x19 | x21
  unsigned long *v34; // x22
  long *v35; // stack - 0x2160 | x19 | x21 | x22
  void *v36; // x0 | x24
  unsigned long v37; // stack - 0x15f0 | x1 | x26 | x28
  unsigned long v38; // d0 | stack - 0xb80 | x20
  long v39; // d0 | q1
  char v40 [16]; // q0 | x1:x0
  unsigned long v41; // q0
  unsigned long v42; // d1 | q1
  char v43 [16]; // q1 | x1:x0
  unsigned long v44; // d2 | q1
  unsigned long v45; // q2
  unsigned long v46; // d3
  char v47 [16]; // q3
  unsigned long v48; // q3
  unsigned long v49; // stack - 0x2198 | x27
  long *v50; // stack - 0x2160 | x0 | x19 | x21
  unsigned long v51; // stack - 0x2158 | x20
  long v52; // q0 | ram 0x10956fc98 | stack - 0x2148 | x19
  unsigned long v53; // d1 | ram 0x10956fca0 | stack - 0x2140
  long v54; // q1 | ram 0x10956fca8 | stack - 0x2138 | x20
  long v55; // stack - 0x2130 | x0 | x8
  long v56; // stack - 0x2128 | x1
  long v57; // stack - 0x2118 | x8 | x9
  long *v58; // stack - 0x2110 | x10 | x19 | x8
  unsigned long v59; // stack - 0x2060
  unsigned int v60; // stack - 0x1bb0
  unsigned int v61; // stack - 0x1b70
  char v62; // stack - 0x1b38
  long *v63; // stack - 0x1b28 | x19 | x21
  long v64; // stack - 0x1b20 | stack - 0x2168 | x8
  long *v65; // stack - 0x1b18 | stack - 0x2190 | x27
  unsigned long v66; // stack - 0x15f0 | stack - 0x88 | x1 | x11 | x26 | x28 | x9
  char v67; // stack - 0x15d0
  unsigned int v68; // stack - 0x15c8
  unsigned int v69; // stack - 0x15b4
  unsigned long v70; // stack - 0x1060
  long v71; // stack - 0xcd8 | x19
  long v72; // q0 | stack - 0x2118 | stack - 0xb98 | w8 | x9
  long v73; // stack - 0xb88 | x10
  unsigned long v74; // stack - 0xb80 | x20
  unsigned long *v75; // stack - 0xb78 | x19
  char v76; // stack - 0x5e8
  long v77; // stack - 0x1e8 | x8
  unsigned long v78; // d0 | d1 | stack - 0x15f8 | stack - 0x80 | stack - 0xb0
  unsigned long v79; // q0 | q1 | stack - 0x15f0 | stack - 0x78 | stack - 0xa8
  unsigned long v80; // stack - 0x88 | x11 | x9
  unsigned long v81; // d0 | d1 | stack - 0x15f8 | stack - 0x80
  unsigned long v82; // q0 | q1 | stack - 0x15f0 | stack - 0x78
  
  v70 = 0;
  v59 = 0;
  __RNvMsv_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window19bindings_for_action(&v4,a5,a3,a4);
  v29 = a0; // branch-flip
  if (v51) {
    v35 = v50;
    v25 = v51 >> 1;
    if (v25) {
      v32 = &v50[v51 * 0x16 + -10];
      v29 = &v50[10];
      do {
        v28 = v29[-10];
        v27 = v29[-9];
        v39 = v32[-0xb];
        v29[-10] = v32[-0xc];
        v29[-9] = v39;
        v32[-0xc] = v28;
        v32[-0xb] = v27;
        v28 = v29[-8];
        v27 = v29[-7];
        v39 = v32[-9];
        v29[-8] = v32[-10];
        v29[-7] = v39;
        v32[-10] = v28;
        v32[-9] = v27;
        v28 = v29[-6];
        v27 = v29[-5];
        v39 = v32[-7];
        v29[-6] = v32[-8];
        v29[-5] = v39;
        v32[-8] = v28;
        v32[-7] = v27;
        v28 = v29[-4];
        v27 = v29[-3];
        v39 = v32[-5];
        v29[-4] = v32[-6];
        v29[-3] = v39;
        v32[-6] = v28;
        v32[-5] = v27;
        v28 = v29[-2];
        v27 = v29[-1];
        v39 = v32[-3];
        v29[-2] = v32[-4];
        v29[-1] = v39;
        v32[-4] = v28;
        v32[-3] = v27;
        v28 = *v29;
        v27 = v29[1];
        v39 = v32[-1];
        *v29 = v32[-2];
        v29[1] = v39;
        v32[-2] = v28;
        v32[-1] = v27;
        v28 = v29[2];
        v27 = v29[3];
        v39 = v32[1];
        v29[2] = *v32;
        v29[3] = v39;
        *v32 = v28;
        v32[1] = v27;
        v28 = v29[4];
        v27 = v29[5];
        v39 = v32[3];
        v29[4] = v32[2];
        v29[5] = v39;
        v32[2] = v28;
        v32[3] = v27;
        v28 = v29[6];
        v27 = v29[7];
        v39 = v32[5];
        v29[6] = v32[4];
        v29[7] = v39;
        v32[4] = v28;
        v32[5] = v27;
        v28 = v29[8];
        v27 = v29[9];
        v39 = v32[7];
        v29[8] = v32[6];
        v29[9] = v39;
        v32[6] = v28;
        v32[7] = v27;
        v40 = *(char (*)[16])&v29[10];
        v28 = v32[9];
        v29[10] = v32[8];
        v29[0xb] = v28;
        *(char (*)[16])&v32[8] = v40;
        v32 = &v32[-0x16];
        v29 = &v29[0x16];
        v25 -= 1;
      } while (v25);
    }
    v23 = (struct_12 *)(*dat_1099fcff8)();
    if (v23->field_0x10 != '\x01') { // branch-flip
      v40 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v56 = SUB168(v40,8);
      v55 = SUB168(v40,0);
      v23->field_0x8 = v56;
      v23->field_0x10 = 1;
    }
    else {
      v55 = v23->field_0x0;
      v56 = v23->field_0x8;
    }
    v23->field_0x0 = v55 + 1;
    v7 = dat_10956fc90;
    v52 = dat_10956fc98;
    v53 = dat_10956fca0;
    v54 = dat_10956fca8;
    v11 = NULL;
    v57 = 8;
    v58 = NULL;
    v16 = v35;
    v64 = v4;
    v34 = (unsigned long *)((unsigned long)&v5 | 4);
    v32 = v35;
    v33 = v35;
    v65 = &v35[v51 * 0x16];
    do {
      v29 = &v33[0x16];
      v63 = v29;
      if (*(int *)v33 == 2) break;
      v5 = CONCAT44(((unsigned int *)&v5)[1],*(int *)v33);
      v38 = *(unsigned long *)((long)v32 + 0x24);
      v41 = *(unsigned long *)((long)v32 + 0x2c);
      v42 = *(unsigned long *)((long)v32 + 0x14);
      v44 = *(unsigned long *)((long)v32 + 0x1c);
      v45 = *(unsigned long *)((long)v32 + 0xc);
      *v34 = *(unsigned long *)((long)v32 + 4);
      v34[1] = v45;
      v34[2] = v42;
      v34[3] = v44;
      v34[4] = v38;
      v34[5] = v41;
      v38 = *(unsigned long *)((long)v32 + 0x44);
      v41 = *(unsigned long *)((long)v32 + 0x4c);
      v42 = *(unsigned long *)((long)v32 + 0x5c);
      v44 = *(unsigned long *)((long)v32 + 100);
      v45 = *(unsigned long *)((long)v32 + 0x6c);
      v46 = *(unsigned long *)((long)v32 + 0x34);
      v48 = *(unsigned long *)((long)v32 + 0x3c);
      v34[10] = *(unsigned long *)((long)v32 + 0x54);
      v34[0xb] = v42;
      v34[0xc] = v44;
      v34[0xd] = v45;
      v34[6] = v46;
      v34[7] = v48;
      v34[8] = v38;
      v34[9] = v41;
      v40 = *(char (*)[16])((long)v32 + 0x84);
      v43 = *(char (*)[16])((long)v32 + 0x94);
      v47 = *(char (*)[16])((long)v32 + 0x74);
      *(char (*)[16])((long)v34 + 0x9c) = *(char (*)[16])&v32[0x14];
      *(char (*)[16])&v34[0x10] = v40;
      *(char (*)[16])&v34[0x12] = v43;
      *(char (*)[16])&v34[0xe] = v47;
      v40 = __RNvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB4_10KeyBinding10keystrokes(&v5);
      __RNvNtNtCsEUXNfmgVVH_2ui10components10keybinding19text_for_keystrokes(v6,SUB168(v40,0),SUB168(v40,8),a6);
      if (!(__RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCshxvaOLs88l5_5alloc6string6StringuNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertCs8hsSsqM5tuH_9delta_app(&v7,v6) & 1)) {
        if (v58) {
          __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(v8);
          __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v9,0x107bbe98d,2);
          v62 = 0;
          v60 = 2;
          v61 = 0xe;
          __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v10,v8,s_10957d0c0);
          v32 = v58;
          if (v58 == v11)
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtNtCsEUXNfmgVVH_2ui10components10data_table9table_row8TableRowNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEE8grow_oneBV_(&v11);
          v26 = (char (*)[16])(v57 + (long)v32 * 0x18);
          *v26 = *(unsigned __int128 *)v10;
          *(unsigned long *)v26[1] = v66;
          v58 = (long *)((long)v32 + 1);
        }
        v40 = __RNvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB4_10KeyBinding10keystrokes(&v5);
        v25 = SUB168(v40,8);
        v28 = SUB168(v40,0);
        if (0x249249249249249 < v25) {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v36);
          goto label_1010cb958;
        }
        v2 = v25 * 0x38;
        if (v2) { // branch-flip
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v36 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v2,8);
          if (!v36) {
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v2); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          if (v25) { // branch-flip
            v30 = 0;
            v37 = v25;
            do {
              if (v2 == v30) break;
              __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v12,v28 + v30);
              v32 = (long *)(v28 + v30 + 0x18);
              v27 = *v32;
              if (v27 != -1) {
                __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v10,v32);
                v81 = *(unsigned long *)&v10[8];
                v82 = v66;
                v27 = *(unsigned long *)v10;
              }
              v26 = (char (*)[16])((long)v36 + v30);
              memcpy(&v10,&v12,0x10);
              v66 = v80;
              v78 = v81;
              v79 = v82;
              *v26 = *(unsigned __int128 *)v12;
              *(unsigned long *)v26[1] = v80;
              *(long *)&v26[1][8] = v27;
              *(unsigned long *)v26[2] = v81;
              *(unsigned long *)&v26[2][8] = v82;
              v1 = *(unsigned int *)(v28 + v30 + 0x30);
              v26[3][4] = *(char *)(v28 + v30 + 0x34);
              *(unsigned int *)v26[3] = v1;
              v30 += 0x38;
              v37 -= 1;
            } while (v37);
            v31 = 0;
            v49 = v2;
          }
          else {
            v49 = 0;
            v31 = 1;
          }
        }
        else {
          v49 = 0;
          v31 = 1;
          v36 = (void *)0x8;
        }
        v40 = __RNvNtCshxvaOLs88l5_5alloc2rc32rc_inner_layout_for_value_layout(8,v2);
        v43 = __RNvNtCshxvaOLs88l5_5alloc2rc32rc_inner_layout_for_value_layout(8,v2);
        v24 = SUB168(v43,0);
        if (SUB168(v43,8)) {
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v24 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(SUB168(v43,8),v24);
        }
        if (!v24) {
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(SUB168(v40,0),SUB168(v40,8));
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v2);
        }
        *v24 = 1;
        v24[1] = 1;
        memcpy(&v24[2],v36,v2);
        if (!v31)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v49,8);
        *(unsigned long *)&v10[8] = (unsigned long)v24;
        v67 = 0xff;
        *(unsigned int *)v10 = 2;
        v68 = 0xffffffff;
        v69 = 0;
        v66 = v25;
        __RNvXse_NtNtCsEUXNfmgVVH_2ui10components10keybindingNtB5_10KeyBindingNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v12,v10,s_10957d0d8);
        v32 = v58;
        if (v58 == v11)
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtNtCsEUXNfmgVVH_2ui10components10data_table9table_row8TableRowNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEE8grow_oneBV_(&v11);
        v26 = (char (*)[16])(v57 + (long)v32 * 0x18);
        *v26 = *(unsigned __int128 *)v12;
        *(unsigned long *)v26[1] = v80;
        v58 = (long *)((long)v32 + 1);
      }
      v24 = v75;
      v38 = v74;
      if ((void *)*v75)
        (*(void *)*v75)(v74);
      if (v24[1])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38,v24[1],v24[2]);
      __RNvXsz_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecANtNtNtCsknDSj2gI8Pz_4gpui8platform9keystroke19KeybindingKeystrokej2_ENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v13);
      if ((v15[0]) && (v28 = *v15[0], *v15[0] = v28 + -1, !(v28 + -1)))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtNtCsknDSj2gI8Pz_4gpui6keymap7context26KeyBindingContextPredicateE9drop_slowBJ_(v15);
      else {
      }
      if ((unsigned char)v72 != 0xff) {
        if (0x19 <= (unsigned char)v72) {
          v28 = *v14;
          *v14 = v28 + -1;
          LORelease();
          if (v28 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&v14);
          }
        }
      }
      v32 = v29;
      v33 = v29;
    } while (v29 != &v35[v51 * 0x16]);
    __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCsknDSj2gI8Pz_4gpui6keymap7binding10KeyBindingENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&v16);
    __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v17,s_10957d090);
    *(unsigned long *)(v71 + 0x198) = 0x3ec0000000000001;
    *(unsigned long *)(v71 + 0x1a8) = 0x3ec0000000000001;
    *(unsigned long *)(v71 + 0x1e8) = 0x3f80000000000002;
    *(char *)(v71 + 0x27c) = 6;
    *(unsigned long *)(v71 + 0x120) = 0x3f80000000000000;
    v28 = *(long *)__RNvMsa_Csl6pDUPZQ0oq_5themeNtB5_11GlobalTheme5theme(a6);
    v5 = *(long *)(v28 + 0x35c);
    v72 = *(unsigned long *)(v28 + 0x364);
    *(unsigned int *)(v71 + 0x250) = 1;
    *(long *)(v71 + 0x254) = v5;
    *(long *)(v71 + 0x25c) = v72;
    memcpy(v10,v17,0x530);
    __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(&v5);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v18,a1,a2);
    v76 = 0;
    __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&v16,&v5,0x1095112a8);
    __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v19,&v16);
    memcpy(&v16,v10,0x530);
    __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v20,s_10957d0a8);
    *(unsigned long *)(v77 + 0x1b8) = 0x3e80000000000001;
    *(unsigned long *)(v77 + 0x1c0) = 0x3e80000000000001;
    v73 = v57 + (long)v58 * 0x18;
    v5 = v57;
    v72 = v57;
    v14 = v11;
    __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterB1k_ENCINvYINtNtNtB1o_8elements3div8StatefulNtB4J_3DivENtB1m_13ParentElement8childrenB1k_INtB3M_3VecB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v21,&v5);
    memcpy(&v5,v20,0x530);
    __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8hsSsqM5tuH_9delta_app(v10,&v5);
    __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v22,v10);
    memcpy(v10,&v16,0x530);
    __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8hsSsqM5tuH_9delta_app(a0,v10);
    v27 = v52;
    if (!v52)
      return;
    if (v54) {
      v35 = &v7[1];
      v28 = *v7;
      v25 = CONCAT17(-(0 <= v28),CONCAT16(-('\0' <= (char)((unsigned long)v28 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v28 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v28 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v28 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v28 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v28 >> 8)),-('\0' <= (char)v28)))))))) & 0x8080808080808080;
      v29 = v7;
      v28 = v54;
      do {
        while (!v25) {
          v32 = &v35[1];
          v39 = *v35;
          v29 = &v29[-0x18];
          v25 = CONCAT17(-(0 <= v39),CONCAT16(-('\0' <= (char)((unsigned long)v39 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v39 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v39 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v39 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v39 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v39 >> 8)),-('\0' <= (char)v39)))))))) & 0x8080808080808080;
          v35 = v32;
        }
        v2 = (v25 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v25 >> 7 & 0xff00ff00ff00ff) << 8;
        v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
        v3 = (unsigned long)LZCOUNT(v2 >> 0x20 | v2 << 0x20) >> 3;
        if (v29[-v3 * 3L + -3])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29[-v3 * 3L + -2],v29[-v3 * 3L + -3],1);
        v25 = v25 - 1 & v25;
        v28 -= 1;
      } while (v28);
    }
    v28 = v27 * 0x19 + 0x21;
    if (!v28)
      return;
    v50 = &v7[v27 * -3 + -3];
  }
  else {
label_1010cb958:
    *v29 = 0;
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCsknDSj2gI8Pz_4gpui6keymap7binding10KeyBindingENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&v4);
    if (!v4)
      return;
    v28 = v4 * 0xb0;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50,v28,8);
  return;
}
