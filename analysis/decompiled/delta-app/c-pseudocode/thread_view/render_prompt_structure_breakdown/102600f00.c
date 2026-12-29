// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::render_prompt_structure_breakdown
// Address: 0x102600f00; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs8IpwkmZUuEM_11thread_view33render_prompt_structure_breakdown(unsigned long a0,void *a1,long *a2,void *a3,unsigned long a4) // return-dupe
{
  int v1; // w26 | w27
  int v2; // w23 | w27
  long v3; // stack - 0x1148 | stack - 0xa8 | x8 | x9
  long v4; // stack - 0x90 | x0 | x8
  char *v5; // d0 | stack - 0x610 | stack - 0x630 | x11 | x8
  char v6 [17]; // stack - 0x71
  long v7; // stack - 0xf0 | stack - 0xf8 | x21 | x25 | x8
  char v8 [8]; // stack - 0x2b8 | w8
  char v9 [1016]; // stack - 0xb60
  long *v10; // stack - 0x1128 | x1 | x8
  char v11 [192]; // stack - 0x1120
  char v12 [24]; // stack - 0xb80
  long v13; // stack - 0xf0 | tmp_ldxn | x25 | x8
  long v14; // stack - 0xf8 | x0 | x21 | x8 | x9
  int *v15; // x8
  char (*v16)[16]; // x8
  char (*v17)[16]; // stack - 0x1130 | stack - 0x88 | x8 | x9
  unsigned long v18; // stack - 0x80 | x10 | x26
  long v19; // stack - 0xe8 | x24
  int *v20; // stack - 0xa0 | x19 | x25
  char v21 [16]; // q0
  unsigned long v22; // d1
  unsigned long v23; // q1
  unsigned long v24; // stack - 0x1060
  unsigned int v25; // stack - 0xbe0
  unsigned int v26; // stack - 0xba0
  char v27; // stack - 0xb68
  long v28; // stack - 0x768 | x8
  unsigned long v29; // q0 | stack - 0x628
  char v30 [16]; // q0 | stack - 0x620
  char *v31; // stack - 0x610 | stack - 0x630 | x11
  unsigned long v32; // stack - 0x608
  long v33; // stack - 0x600 | stack - 0x620 | x8
  unsigned long v34; // stack - 0x5f8 | stack - 0x618 | x9
  unsigned long v35; // stack - 0x5f0 | x10
  char v36; // stack - 0x2b0
  char *v37; // stack - 0x2a8
  unsigned long v38; // stack - 0x2a0
  long v39; // stack - 0xf0 | x25 | x8
  long v40; // stack - 0xe8 | stack - 0xf8 | x21 | x24 | x8
  long v41; // stack - 0xe0 | x8
  unsigned long v42; // stack - 0xd8
  long *v43; // stack - 0xd0 | x8
  long **v44; // stack - 0xc8 | x8
  void *v45; // stack - 0x1138 | stack - 0xc0 | x19 | x2 | x20
  unsigned long v46; // stack - 0x1150 | stack - 0xb8 | x21 | x3 | x9
  char *v47; // stack - 0xb0 | x8
  int *v48; // stack - 0xa0 | x19 | x25
  long v49; // stack - 0x98 | x8
  char (*v50)[16]; // stack - 0x1130 | stack - 0x88 | x8 | x9
  unsigned long v51; // stack - 0x80 | x10 | x26
  
  v24 = 0;
  v10 = a2; // branch-flip
  if (a1) {
    __RNvCs8IpwkmZUuEM_11thread_view27prompt_structure_components(&v3,a1);
    v33 = *(long *)*(char (*)[16])((long)a1 + 0x28);
    v34 = ((unsigned long *)a1)[6];
    *(unsigned __int128 *)v30 = *(char (*)[16])((long)a1 + 0x28);
    v35 = ((unsigned long *)a1)[7];
    if (!v33)
      v35 = 0;
    v5 = (char *)(unsigned long)(v33 != 0);
    v29 = 0;
    v32 = 0;
    v31 = v5;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtCs8IpwkmZUuEM_11thread_view18PromptStructureRowEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB2o_6filter6FilterINtNtNtNtB6_11collections5btree3map4IterNtNtB6_6string6StringyENCNvB13_21prompt_structure_rows0ENCB4x_s_0EE9from_iterB13_(&v4,&v5);
    v5 = v6;
    if (2 <= v51) {
      if (0x15 <= v51) // branch-flip
        __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtCs8IpwkmZUuEM_11thread_view18PromptStructureRowNCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keyINtNtB8_3cmp7ReverseyENCNvB11_21prompt_structure_rowss0_0E0INtNtB1U_3vec3VecBZ_EEB11_(v50,v51,&v5);
      else {
        __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtCs8IpwkmZUuEM_11thread_view18PromptStructureRowNCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_11sort_by_keyINtNtBa_3cmp7ReverseyENCNvB1o_21prompt_structure_rowss0_0E0EB1o_(v50,v51,1,&v5);
      }
    }
    v7 = 0;
    v39 = 8;
    v40 = 0;
    if (v49) { // branch-flip
      if (v51) { // branch-flip
        v19 = 0;
        v20 = v48;
        do {
          v1 = *v20;
          if (v1 == 2) break;
          v2 = v20[1];
          v5 = *(char **)&v20[2];
          v29 = *(unsigned long *)&v20[4];
          *(unsigned __int128 *)v30 = *(char (*)[16])&v20[6];
          if (v19 == v7)
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs8IpwkmZUuEM_11thread_view18PromptStructureRowE8grow_oneBO_(&v7);
          v15 = (int *)(v39 + v19 * 0x28);
          *v15 = v1;
          v15[1] = v2;
          *(char **)&v15[2] = v5;
          *(unsigned long *)&v15[4] = v29;
          *(char (*)[16])&v15[6] = *(unsigned __int128 *)v30;
          v40 = v19 + 1;
          v19 = v40;
          if ((v1 == 1) && (v2 == 4)) {
            if ((unsigned long)(v7 - v40) < v51)
              __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(&v7,v40,v51,8,0x28);
            v16 = (char (*)[16])(v39 + v40 * 0x28);
            v19 = v51 + v40;
            v17 = v50;
            v18 = v51;
            do {
              v21 = *v17;
              v22 = *(unsigned long *)v17[1];
              v23 = *(unsigned long *)&v17[1][8];
              *(unsigned long *)v16[2] = *(unsigned long *)v17[2];
              *v16 = v21;
              *(unsigned long *)v16[1] = v22;
              *(unsigned long *)&v16[1][8] = v23;
              v16 = (char (*)[16])&v16[2][8];
              v17 = (char (*)[16])&v17[2][8];
              v18 -= 1;
            } while (v18);
            v40 = v19;
          }
          v20 = &v20[10];
        } while (v20 != &v48[v49 * 10]);
      }
      else {
        v19 = 0;
        do {
          v20 = &v48[v19 * 10];
          v1 = *v20;
          if (v1 == 2) break;
          v2 = v20[1];
          v5 = *(char **)&v20[2];
          v29 = *(unsigned long *)&v20[4];
          *(unsigned __int128 *)v30 = *(char (*)[16])&v20[6];
          if (v19 == v7)
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs8IpwkmZUuEM_11thread_view18PromptStructureRowE8grow_oneBO_(&v7);
          v15 = (int *)(v39 + v19 * 0x28);
          *v15 = v1;
          v15[1] = v2;
          *(char **)&v15[2] = v5;
          *(unsigned long *)&v15[4] = v29;
          *(char (*)[16])&v15[6] = *(unsigned __int128 *)v30;
          v19 += 1;
          v40 = v19;
        } while (&v20[10] != &v48[v49 * 10]);
      }
    }
    else {
      v19 = 0;
    }
    if (v3) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48,v3 * 0x28,8);
      v19 = v40;
    }
    v13 = v39;
    v14 = v7;
    if (v4)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50,v4 * 0x28,8);
    if (v19) {
      v4 = __RNvMs_CsdNV5Aq88hmr_5agentNtB4_24PromptStructureBreakdown11total_bytes(a1);
      __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6v_flex(&v5,0x109636788);
      if (v8[0] != '\xff')
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsknDSj2gI8Pz_4gpui6window9ElementIdECs8IpwkmZUuEM_11thread_view(v8);
      v8[0] = '\x02';
      v36 = 0x18;
      v37 = "prompt-structure-rows";
      v38 = 0x15;
      memcpy(v9,&v5,0x530);
      *(unsigned long *)(v28 + 0x1e8) = 0x3f80000000000002;
      *(unsigned long *)(v28 + 0x1b8) = 0x3ec0000000000001;
      *(unsigned long *)(v28 + 0x1c0) = 0x3ec0000000000001;
      *(unsigned long *)(v28 + 0x210) = 0x41a0000000000001;
      *(char *)(v28 + 0x271) = 3;
      v41 = v13 + v19 * 0x28;
      v7 = v13;
      v40 = v14;
      v43 = &v4;
      v42 = 0;
      v44 = &v10;
      v47 = v6;
      v39 = v13;
      v45 = a3;
      v46 = a4;
      __RINvYINtNtNtCsknDSj2gI8Pz_4gpui8elements3div8StatefulNtB6_3DivENtNtBa_7element13ParentElement8childrenB3_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB1K_9enumerate9EnumerateINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterNtCs8IpwkmZUuEM_11thread_view18PromptStructureRowEENCNvB3M_33render_prompt_structure_breakdowns_0EEB3M_(&v5,v9,&v7);
      __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newINtNtNtB8_8elements3div8StatefulNtBX_3DivEECs8IpwkmZUuEM_11thread_view(a0,&v5);
      v14 = ((long *)a3)[1];
      goto label_102601278;
    }
  }
  else {
    v14 = 0;
    v13 = 8;
  }
  __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(v11);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v12,"No prompt data availableprompt-structure-rows",0x18);
  v27 = 0;
  v25 = 2;
  v26 = 0xe;
  __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(a0,v11,0x109636770);
  if (v14)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v14 * 0x28,8);
  v14 = ((long *)a3)[1];
label_102601278:
  if (v14 != -1) {
    v13 = *(long *)(v14 + 8);
    *(long *)(v14 + 8) = v13 + -1;
    LORelease();
    if (v13 == 1) {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,0x50,8);
    }
  }
  v14 = *v10;
  *v10 = v14 + -1;
  if (!(v14 + -1)) {
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell4CellINtNtBI_6option6OptionTjNtCs8IpwkmZUuEM_11thread_view20PromptStructureColorEEEE9drop_slowB1B_(&v10);
    return;
  }
  return;
}
