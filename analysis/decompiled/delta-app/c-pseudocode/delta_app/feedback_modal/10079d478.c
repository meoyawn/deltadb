// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::feedback_modal::FeedbackModal>::new
// Address: 0x10079d478; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_NtCs8hsSsqM5tuH_9delta_app14feedback_modalNtB4_13FeedbackModal3new(struct_25 *a0,long *a1,unsigned long a2,unsigned long a3,unsigned long a4,unsigned long a5,struct_26 *a6,long *a7,unsigned long *a8,unsigned long a9,unsigned long a10,unsigned long *a11) // return-dupe
{
  unsigned int v1; // w10 | w12
  unsigned char *v2; // x21 | x9
  void *v3; // pc | x9
  unsigned int v4; // w12
  char v5 [16]; // q0 | q1 | q8 | stack - 0x3f2c | stack - 0x3f30
  char v6 [16]; // q1 | stack - 0x3f18
  char v7 [16]; // q0 | stack - 0x1dc | stack - 0x1e0 | stack - 0x3ee0 | x1
  unsigned long v8; // stack + 0x0 | x22
  unsigned long v9; // stack + 0x8 | x21
  unsigned long *v10; // stack - 0x3f28
  unsigned long *v11; // stack - 0x3f20
  unsigned int v12; // stack - 0x1e0
  unsigned int v13; // stack - 0x1dc
  unsigned char *v14; // x11 | x9
  unsigned long v15; // d0 | stack - 0x1e0 | stack - 0x4018
  unsigned long v16; // d1 | stack - 0x200
  unsigned long v17; // d0 | d1 | stack - 0x1c0 | stack - 0xa0
  unsigned int v18; // stack - 0xc0 | w1
  unsigned int v19; // stack - 0x3f30
  unsigned int v20; // stack - 0x1e0
  unsigned long v21; // d0 | stack - 0xc8 | w8 | x27
  unsigned long v22; // d0 | stack - 0x3fb0
  long *v23; // q0 | stack - 0x1d8 | stack - 0x3ea0 | x8
  unsigned long v24; // d0 | stack - 0x3f90
  unsigned long v25; // d0 | stack - 0x3f70
  unsigned long v26; // d0 | stack - 0x3f50
  long *v27; // stack - 0x4020 | x0 | x27 | x8
  unsigned long v28; // stack - 0x3f48 | x0 | x8
  unsigned long v29; // x0 | x20
  unsigned char *v30; // x11 | x21 | x9
  long v31; // tmp_ldxn | x20 | x8 | x9
  unsigned long *v32; // stack + 0x10 | stack - 0x1e0 | stack - 0x3f28 | stack - 0x4058 | x23 | x7
  unsigned long v33; // stack - 0xc8 | x22 | x27
  unsigned long *v34; // x28
  unsigned long v35; // d0 | stack - 0x3f50
  unsigned long v36; // q0
  unsigned long v37; // d1
  unsigned long v38; // q1
  unsigned long v39; // q0 | stack - 0x4010
  unsigned long v40; // d1 | stack - 0x4008
  unsigned long v41; // q1 | stack - 0x4000
  char v42 [16]; // q1 | stack - 0x3ff8
  unsigned long v43; // d0 | stack - 0x3fd8
  unsigned long v44; // q0 | stack - 0x3fd0
  unsigned long v45; // d1 | stack - 0x3fc8
  unsigned long v46; // q1 | stack - 0x3fc0
  unsigned long v47; // stack - 0x3fb8 | x8
  unsigned long v48; // q0 | stack - 0x3fa8
  unsigned long v49; // d1 | stack - 0x3fa0
  unsigned long v50; // q1 | stack - 0x3f98
  unsigned long v51; // q0 | stack - 0x3f88
  unsigned long v52; // d1 | stack - 0x3f80
  unsigned long v53; // q1 | stack - 0x3f78
  unsigned long v54; // q0 | stack - 0x3f68
  unsigned long v55; // d1 | stack - 0x3f60
  unsigned long v56; // q1 | stack - 0x3f58
  unsigned long v57; // stack - 0x3f48 | x0 | x8
  char v58 [16]; // q1 | stack - 0x3f40
  unsigned int v59; // stack - 0x3f2c
  unsigned long *v60; // q0 | stack - 0x3f28 | stack - 0x4058 | x21 | x23 | x7 | x9
  unsigned long *v61; // stack - 0x3f20 | x21
  unsigned long v62; // d0 | stack - 0x3f18
  unsigned long v63; // d1 | stack - 0x3f10 | stack - 0xa0
  unsigned long v64; // q1 | stack - 0x3f08 | stack - 0x98
  unsigned long v65; // stack - 0x1d0 | stack - 0x3ed0 | x8
  unsigned long v66; // d0 | stack - 0x3ea8 | w8
  unsigned long v67; // stack - 0x1d0 | stack - 0x3e98 | x8
  unsigned long v68; // stack - 0x1d0 | stack - 0x3e90 | stack - 0x3ed0 | x8
  unsigned long v69; // stack - 0x3070
  unsigned long v70; // stack - 0x2070
  unsigned long v71; // stack - 0x1070
  unsigned int v72; // stack - 0x210
  unsigned long v73; // q1 | stack - 0x1f8
  unsigned long v74; // d0 | stack - 0x1f0
  unsigned long v75; // q0 | stack - 0x1e8
  unsigned int v76; // stack - 0x1dc
  long *v77; // q0 | stack - 0x1d8
  unsigned long v78; // d1 | stack - 0x1d0 | stack - 0x3ed0 | stack - 0x4008 | x8
  unsigned long v79; // d0 | q1 | stack - 0x1c8 | stack - 0x4000
  char v80 [16]; // q1 | stack - 0x1c0 | stack - 0x3ff8
  unsigned long v81; // d0 | stack - 0x1a0 | stack - 0x3fd8
  unsigned long v82; // q0 | stack - 0x198 | stack - 0x3fd0
  unsigned long v83; // d1 | stack - 0x190 | stack - 0x3fc8
  unsigned long v84; // q1 | stack - 0x188 | stack - 0x3fc0
  unsigned long v85; // stack - 0x180 | stack - 0x3fb8 | x8
  unsigned int v86; // stack - 0xbc | w2
  long v87; // d1 | stack - 0xb8 | x0
  unsigned long v88; // q1 | stack - 0xb0
  unsigned long v89; // q0 | q1 | stack - 0x1b8 | stack - 0x98
  unsigned long v90; // d1 | stack - 0x90
  unsigned long v91; // q1 | stack - 0x88
  
  v32 = a11;
  v71 = 0;
  v70 = 0;
  v69 = 0;
  v34 = &a6->field_0x60;
  v31 = *v34;
  v27 = a1;
  if (v31 != -1) {
    v2 = *(unsigned char **)a6->field_0x68;
    v33 = a6->field_0x70;
    if (0x20 <= v33) // branch-flip
      v28 = __RNvNtNtCs8Mbv00yxnRz_4core3str5count14do_count_chars(v2,v33);
    else {
      v28 = __RNvNtNtCs8Mbv00yxnRz_4core3str5count23char_count_general_case();
    }
    if (v28 < 0x81) {
      v30 = v2;
      do {
        if (v30 == &v2[v33]) {
          v60 = (unsigned long)a6->field_0x70;
          v59 = (unsigned int)((unsigned long)*(unsigned long *)a6->field_0x68 >> 0x20);
          v19 = (unsigned int)*(unsigned long *)a6->field_0x68;
          goto label_10079d5f4;
        }
        v1 = *v30;
        v14 = &v30[1];
        if ((char)*v30 <= '\xff') {
          if (0xe0 <= v1) { // branch-flip
            v4 = v30[2] & 0x3f | (v30[1] & 0x3f) << 6;
            if (0xf0 <= v1) { // branch-flip
              v1 = v30[3] & 0x3f | v4 << 6 | (v1 & 7) << 0x12;
              v14 = &v30[4];
            }
            else {
              v1 = v4 | (v1 & 0x1f) << 0xc;
              v14 = &v30[3];
            }
          }
          else {
            v1 = v30[1] & 0x3f | (v1 & 0x1f) << 6;
            v14 = &v30[2];
          }
        }
        v30 = v14;
      } while ((0x20 <= v1) && (0x21 <= v1 - 0x7f));
    }
    if (v31)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v31,1);
    v31 = -1;
  }
label_10079d5f4:
  *v34 = v31;
  a6->field_0x68[0] = (char)v19;
  a6->field_0x68[1] = (char)((unsigned int)v19 >> 8);
  a6->field_0x68[2] = (char)((unsigned int)v19 >> 0x10);
  a6->field_0x68[3] = (char)((unsigned int)v19 >> 0x18);
  a6->field_0x68[4] = (char)v59;
  a6->field_0x68[5] = (char)((unsigned int)v59 >> 8);
  a6->field_0x68[6] = (char)((unsigned int)v59 >> 0x10);
  a6->field_0x68[7] = (char)((unsigned int)v59 >> 0x18);
  a6->field_0x70 = (unsigned long)v60;
  __RINvMs18_NtCs3D23YHuNlAj_7deltadb6clientNtB7_11LocalClient16create_ephemeralNtB7_6BufferNCNvMs_NtCs8hsSsqM5tuH_9delta_app14feedback_modalNtB1v_13FeedbackModal3news_0EB1x_(&v15,&a1[2]);
  v33 = *v32;
  *(unsigned __int128 *)v5 = __RNvMs_NtNtCsEUXNfmgVVH_2ui6styles10typographyNtB4_8TextSize4rems(2,v33);
  *(long *)(v33 + 0x568) = *(long *)(v33 + 0x568) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCsjU9zNRQX3kr_7editor66EditorECs8hsSsqM5tuH_9delta_app(&v16,v33 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v17,&v16);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&v18,&v16);
  v81 = v43;
  v82 = v44;
  v83 = v45;
  v84 = v46;
  v85 = v47;
  v76 = (unsigned int)((unsigned long)v15 >> 0x20);
  v20 = (unsigned int)v15;
  v77 = (long *)v39;
  v78 = v40;
  v79 = v41;
  memcpy(&v80,&v42,0x10);
  v21 = v33;
  __RNvMsf_CsjU9zNRQX3kr_7editor6NtB5_6Editor30new_file_editor_with_font_size(&v19,*(unsigned __int128 *)v5,&v20,1,&v21);
  v72 = 0;
  if (v87 != -1) {
    v31 = *(long *)(v87 + 8);
    *(long *)(v87 + 8) = v31 + -1;
    LORelease();
    if (v31 == 1) {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v87,0x50,8);
    }
  }
  if (*(long *)(v33 + 0x148)) // branch-flip
    v79 = *(unsigned long *)(*(long *)(v33 + 0x140) + *(long *)(v33 + 0x148) * 8 + -8);
  else {
    v79 = 0;
  }
  v78 = SUB168(dat_107397880,8);
  v77 = SUB168(dat_107397880,0);
  v20 = 5;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v33,&v20);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCsjU9zNRQX3kr_7editor66EditorECs8hsSsqM5tuH_9delta_app(&v22,v33 + 0x28,&v16,&v19);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v33);
  *(long *)(v33 + 0x568) = *(long *)(v33 + 0x568) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCs6PNnNduvsdy_10text_input9TextInputECs8hsSsqM5tuH_9delta_app(&v16,v33 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v17,&v16);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&v18,&v16);
  v21 = v33;
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput3new(&v19,&v21);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v20,0x10776f163,0x23);
  if (0x19 <= (unsigned char)v66) {
    v31 = *v23;
    *v23 = v31 + -1;
    LORelease();
    if (v31 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&v23);
    }
  }
  v66 = CONCAT44(v76,v20);
  v23 = v77;
  v67 = v78;
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput13set_font_size(*(unsigned __int128 *)v5,&v19,&v21);
  memcpy(&v20,&v19,0x118);
  if (v87 != -1) {
    v31 = *(long *)(v87 + 8);
    *(long *)(v87 + 8) = v31 + -1;
    LORelease();
    if (v31 == 1) {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v87,0x50,8);
    }
  }
  if (*(long *)(v33 + 0x148)) // branch-flip
    v62 = *(unsigned long *)(*(long *)(v33 + 0x140) + *(long *)(v33 + 0x148) * 8 + -8);
  else {
    v62 = 0;
  }
  v63 = v17;
  v64 = v89;
  v61 = SUB168(dat_106fed610,8);
  v11 = v61;
  v60 = SUB168(dat_106fed610,0);
  v10 = v60;
  v19 = 5;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v33,&v19);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCs6PNnNduvsdy_10text_input9TextInputECs8hsSsqM5tuH_9delta_app(&v24,v33 + 0x28,&v16,&v20);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v33);
  *(long *)(v33 + 0x568) = *(long *)(v33 + 0x568) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCs6PNnNduvsdy_10text_input9TextInputECs8hsSsqM5tuH_9delta_app(&v16,v33 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v17,&v16);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&v18,&v16);
  v21 = v33;
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput3new(&v19,&v21);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v20,0x10776f186,0x16);
  if (0x19 <= (unsigned char)v66) {
    v31 = *v23;
    *v23 = v31 + -1;
    LORelease();
    if (v31 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&v23);
    }
  }
  v66 = CONCAT44(v76,v20);
  v23 = v77;
  v67 = v78;
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput13set_font_size(*(unsigned __int128 *)v5,&v19,&v21);
  if (*v34 != -1) {
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v20,v34);
    if (*(unsigned long *)v7)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v7[8],*(unsigned long *)v7,1);
    v65 = v78;
    *(unsigned int *)&v7[4] = v76;
    *(unsigned int *)v7 = v20;
    *(unsigned long *)&v7[8] = (unsigned long)v77;
    v59 = 0;
    v19 = 0;
    v61 = NULL;
    v68 = v78;
    v63 = 0;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v21,v18,v86);
  }
  memcpy(&v20,&v19,0x118);
  if (v87 != -1) {
    v31 = *(long *)(v87 + 8);
    *(long *)(v87 + 8) = v31 + -1;
    LORelease();
    if (v31 == 1) {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v87,0x50,8);
    }
  }
  if (*(long *)(v33 + 0x148)) // branch-flip
    v62 = *(unsigned long *)(*(long *)(v33 + 0x140) + *(long *)(v33 + 0x148) * 8 + -8);
  else {
    v62 = 0;
  }
  v63 = v17;
  v64 = v89;
  v19 = 5;
  v60 = v10;
  v61 = v11;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v33,&v19);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCs6PNnNduvsdy_10text_input9TextInputECs8hsSsqM5tuH_9delta_app(&v25,v33 + 0x28,&v16,&v20);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v33);
  v35 = v32[1];
  v28 = v32[2];
  if ((v28 == 0xffffffffffffffff) || (v31 = *(long *)(v28 + 8), *(long *)(v28 + 8) = v31 + 1, 0 <= v31)) {
    *(unsigned __int128 *)v58 = *(char (*)[16])&v32[3];
    v76 = (unsigned int)((unsigned long)&v26 >> 0x20);
    v13 = v76;
    v20 = SUB84(&v26,0);
    v12 = v20;
    v21 &= 0xffffffffffffff00;
    v59 = (unsigned int)((unsigned long)&v20 >> 0x20);
    v19 = SUB84(&v20,0);
    v26 = v35;
    v57 = v28;
    v60 = &v25;
    v61 = &v21;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v33,&v25,0x10776be01,0x15,&v19,0x10952f810);
    if (v21 & 1) {
      v21 &= 0xffffffffffffff00;
      v60 = &v24;
      v59 = (unsigned int)((unsigned long)&v20 >> 0x20);
      v19 = SUB84(&v20,0);
      v61 = &v21;
      v20 = v12;
      v76 = v13;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v33,&v24,0x10776be01,0x15,&v19,0x10952f810);
      if ((char)v21 == '\x01') {
        v9 = a10;
        v8 = a9;
        v32 = &v26;
        if (a7) {
          v59 = (unsigned int)((unsigned long)a7 >> 0x20);
          v19 = SUB84(a7,0);
          v28 = a8[2];
          v3 = (void *)a8[3];
          v60 = a8;
          v32 = a8;
          if (!((*v3)((long)a7 + (v28 - 1 & 0xfffffffffffffff0) + 0x10) & 1)) {
            v31 = *a7;
            *a7 = v31 + -1;
            if (!(v31 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtCs8IpwkmZUuEM_11thread_view12model_picker11ModelPickerEEEL_E9drop_slowB3p_(&v19);
            a7 = NULL;
          }
        }
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12focus_handle(&a0->field_0xb8[0x148],v33,0x109534130);
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12focus_handle(&v16,v33,0x109534148);
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12focus_handle(&v17,v33,0x109534160);
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12focus_handle(&v21,v33,0x109534178);
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12focus_handle(&v20,v33,0x109534190);
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12focus_handle(&v19,v33,0x1095341a8);
        v29 = __RNvMsj_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB5_12ScrollHandle3new();
        v36 = a6->field_0x48;
        v37 = a6->field_0x50;
        v38 = a6->field_0x58;
        a0->field_0x40 = a6->field_0x40;
        a0->field_0x48 = v36;
        a0->field_0x50 = v37;
        a0->field_0x58 = v38;
        v36 = *(unsigned long *)a6->field_0x68;
        a0->field_0x60 = a6->field_0x60;
        a0->field_0x68 = v36;
        a0->field_0x70 = a6->field_0x70;
        v36 = a6->field_0x8;
        v37 = a6->field_0x10;
        v38 = a6->field_0x18;
        a0->field_0x0 = a6->field_0x0;
        a0->field_0x8 = v36;
        a0->field_0x10 = v37;
        a0->field_0x18 = v38;
        *(unsigned __int128 *)v5 = *(char (*)[16])&a6->field_0x20[0x10];
        *(char (*)[16])a0->field_0x20 = *(char (*)[16])a6->field_0x20;
        *(char (*)[16])&a0->field_0x20[0x10] = *(unsigned __int128 *)v5;
        __RNvMNtCsghpBqRFaYSg_4uuid2v4NtB4_4Uuid6new_v4(&a0->field_0x3d8[0x18]);
        a0->field_0x300 = v22;
        a0->field_0x308 = v48;
        a0->field_0x310 = v49;
        a0->field_0x318 = v50;
        a0->field_0x320 = v25;
        a0->field_0x328 = v54;
        a0->field_0x330 = v55;
        a0->field_0x338 = v56;
        a0->field_0x340 = v24;
        a0->field_0x348 = v51;
        a0->field_0x350 = v52;
        a0->field_0x358 = v53;
        a0->field_0x220 = v16;
        a0->field_0x228 = v73;
        a0->field_0x230 = v74;
        a0->field_0x238 = v75;
        a0->field_0x240 = v17;
        a0->field_0x248 = v89;
        a0->field_0x250 = v90;
        a0->field_0x258 = v91;
        a0->field_0x260 = v21;
        a0->field_0x268 = CONCAT44(v86,v18);
        a0->field_0x270 = v87;
        a0->field_0x278 = v88;
        a0->field_0x280 = CONCAT44(v76,v20);
        a0->field_0x288 = v77;
        a0->field_0x290 = v78;
        a0->field_0x298 = v79;
        *(unsigned int *)&v5[4] = v59;
        *(unsigned int *)v5 = v19;
        *(unsigned long *)&v5[8] = (unsigned long)v60;
        *(unsigned long *)&v6[8] = v62;
        *(unsigned long *)v6 = (unsigned long)v61;
        *(char (*)[16])a0->field_0x2a0 = *(unsigned __int128 *)v5;
        *(char (*)[16])&a0->field_0x2a0[0x10] = *(unsigned __int128 *)v6;
        a0->field_0x360 = v29;
        a0->field_0x368 = a2;
        a0->field_0x370 = a3;
        a0->field_0x378 = a4;
        a0->field_0x380 = a5;
        a0->field_0x78 = 0xffffffffffffffff;
        a0->field_0x398 = 0;
        a0->field_0x3b8 = 0;
        a0->field_0x3c0 = a7;
        a0->field_0x3c8 = v32;
        a0->field_0x3d0 = 0;
        a0->field_0xb0 = 0xffffffffffffffff;
        a0->field_0x388 = v8;
        a0->field_0x390 = v9;
        a0->field_0x2c0 = 0xff;
        a0->field_0x2d0 = 0xff;
        a0->field_0x2e0 = 0xff;
        a0->field_0x2f0 = 0xff;
        a0->field_0x400 = 0;
        a0->field_0x420 = 0;
        if (v57 != 0xffffffffffffffff) {
          v31 = *(long *)(v57 + 8);
          *(long *)(v57 + 8) = v31 + -1;
          LORelease();
          if (v31 == 1) {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57,0x50,8);
          }
        }
        v31 = *v27;
        *v27 = v31 + -1;
        if (!(v31 + -1)) {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCs3D23YHuNlAj_7deltadb6client11LocalClientE9drop_slowCs53szLVEzziU_11licenses_ui(&v27);
          return;
        }
        return;
      }
    }
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10952f838);
  }
  (*(void *)SoftwareBreakpoint(1,0x10079dd98))(); // jump-as-call
  return;
}
