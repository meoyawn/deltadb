// Generated c pseudocode; not original source.
// Address: 0x1062969e4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag23merged_timeline_version(unsigned long *a0,void *a1,long *a2,unsigned long *a3) // return-dupe x3
{
  unsigned long *v1; // x24
  unsigned long *v2; // x2 | x21 | x24 | x9
  char v3 [16]; // stack - 0xd0
  char v4 [16]; // stack - 0xc0
  unsigned long v5; // stack - 0xb0
  char v6 [16]; // q0 | stack - 0x120 | stack - 0x160 | x21 | x24 | x8 | x9
  char v7 [16]; // q0 | q1 | stack - 0x120 | stack - 0x160 | stack - 0xb0 | stack - 0xd0 | w8 | x1 | x10 | x11 | x24 | x8 | x9
  char v8 [16]; // q0 | q1 | stack - 0x120 | stack - 0xd0
  unsigned long v9; // stack - 0x100 | stack - 0x128 | stack - 0x138 | stack - 0x158 | x23 | x25 | x8 | x9
  long v10; // stack - 0x88
  char v11; // stack - 0x61
  void *v12; // x0 | x22
  undefined8 v13; // x0
  char *v14; // sp | stack - 0x120 | x0 | x10 | x22 | x9
  unsigned long v15; // stack - 0x100 | stack - 0x118 | stack - 0xb0 | x1 | x10 | x11 | x23 | x24 | x8
  long v16; // x8
  unsigned long v17; // stack - 0x100 | stack - 0x128 | stack - 0x138 | stack - 0x158 | x10 | x12 | x23 | x25 | x8 | x9
  char *v18; // sp | x0 | x22
  char *v19; // sp | x0 | x22
  char v20 [16]; // q0 | q1 | stack - 0x110 | stack - 0x120 | stack - 0x160 | stack - 0xd0 | x1:x0
  char v21 [16]; // q1 | stack - 0x110 | stack - 0x150 | x11 | x2 | x21
  unsigned long v22; // stack - 0x100 | stack - 0x140 | x23
  long v23; // stack - 0x130 | stack - 0x88 | x0
  unsigned long v24; // stack - 0x100 | stack - 0x128 | stack - 0x138 | stack - 0x158 | x23 | x25 | x8 | x9
  char v25 [16]; // q0 | q1 | stack - 0x110 | stack - 0xc0
  unsigned long v26; // d0 | stack - 0x100 | stack - 0xb0 | x23 | x8
  unsigned long v27; // q0 | stack - 0xf8
  unsigned long v28; // d1 | stack - 0xf0
  unsigned long v29; // q1 | stack - 0xe8
  unsigned long v30; // stack - 0xe0 | x8
  char v31 [16]; // q0 | q1 | stack - 0x110 | stack - 0xc0
  unsigned long v32; // d0 | stack - 0x100 | stack - 0xb0 | x8
  unsigned long v33; // q0 | stack - 0xa8 | stack - 0xf8
  unsigned long v34; // d1 | stack - 0xa0 | stack - 0xf0
  unsigned long v35; // q1 | stack - 0x98 | stack - 0xe8
  unsigned long v36; // stack - 0x90 | stack - 0xe0 | x8
  long v37; // stack - 0x80 | x8
  unsigned long *v38; // stack - 0x78 | x8
  void *v39; // stack - 0x70
  
  if (__RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag16contains_version(a1,a3)) {
    if (!((long *)a1)[0x12]) {
      v20 = __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994bd20);
      v15 = SUB168(v20,8);
      v14 = SUB168(v20,0);
label_106296dfc:
      if (0x15 <= v15) goto label_106296e5c;
      __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNvYB1m_NtNtBa_3cmp10PartialOrd2ltEB1q_(v14,v15,1,&v11);
      v19 = v18;
      goto label_106296c18;
    }
    v18 = (char *)__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag15TrackedTimelineINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(((long *)a1)[0x12] + 0x10,a2);
    if ((!v18) || (*(long *)&v18[0x30] == -1)) {
      *(unsigned long *)&v8[8] = (unsigned long)__RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
      *(unsigned long *)v8 = (unsigned long)a2;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v7,0x10943b3c0,v8);
      __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v8);
      v13 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECs3D23YHuNlAj_7deltadb(v7,v8);
      goto label_106296b80;
    }
    if (((unsigned char *)a1)[0xdc] & 1) { // branch-flip
      a2 = (long *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0);
      v16 = *a2;
      if (!v16) {
label_106296e2c:
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994bac8);
        goto label_106296e44;
      }
      v1 = (unsigned long *)&v18[0x60];
      v20 = *(char (*)[16])((long)a1 + 0xdd);
      (**(void **)(*(long *)(v16 + 0x38) + 0x3e0))(v7,*(unsigned long *)(v16 + 0x30),v8,&v18[0x60],a3);
      if (*(unsigned int *)v7 == -1) {
        if (v7[4] & 1) { // branch-flip
          v17 = *(unsigned long *)&v18[0x80];
          v2 = *(unsigned long **)&v18[0x60];
          v15 = *(unsigned long *)&v18[0x68];
          if (v17 <= 1) {
          }
        }
        else {
          if (!(((unsigned char *)a1)[0xdc] & 1)) goto label_106296d70;
          v16 = *a2;
          if (!v16) goto label_106296e2c;
          v20 = *(char (*)[16])((long)a1 + 0xdd);
          (**(void **)(*(long *)(v16 + 0x38) + 0x3e0))(v7,*(unsigned long *)(v16 + 0x30),v8,a3,&v18[0x60]);
          if (*(unsigned int *)v7 != -1) goto label_106296d88;
          if (!(v7[4] & 1)) {
            v15 = *(unsigned long *)&v18[0x68];
            *(unsigned long **)v6 = *(unsigned long **)&v18[0x60];
            if (*(unsigned long *)&v18[0x80] <= 1) {
              v15 = *(unsigned long *)&v18[0x80];
              *(unsigned long **)v6 = v1;
            }
            v17 = a3[1];
            *(unsigned long **)v21 = (unsigned long *)*a3;
            if ((unsigned long)a3[4] <= 1) {
              v17 = a3[4];
              *(unsigned long **)v21 = a3;
            }
            *(unsigned long *)&v6[8] = (unsigned long)&(*(unsigned long **)v6)[v15 * 4];
            *(unsigned long *)&v21[8] = (unsigned long)&(*(unsigned long **)v21)[v17 * 4];
            v32 = 0;
            __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1G_8adapters5chain5ChainINtNtB2I_6copied6CopiedINtNtNtB1I_5slice4iter4IterBJ_EEB39_EEBN_(v8,v6);
            v26 = v32;
            memcpy(&v7,&v8,0x10);
            memcpy(&v20,&v7,0x10);
            memcpy(&v25,&v31,0x10);
            *(unsigned long *)v7 = SUB168(*(unsigned __int128 *)v8,0);
            *(unsigned long *)&v7[8] = SUB168(*(unsigned __int128 *)v8,8);
            v14 = *(unsigned long *)v7;
            if (v32 <= 1) {
              *(unsigned long *)&v7[8] = v32;
              v14 = v7;
            }
            v15 = *(unsigned long *)&v7[8];
            v18 = v6;
            v19 = v6;
            if (*(unsigned long *)&v7[8] <= 1) goto label_106296c18;
            goto label_106296dfc;
          }
          v17 = a3[4];
          v2 = (unsigned long *)*a3;
          v15 = a3[1];
          if (v17 <= 1) {
          }
        }
        a1 = (void *)(v15 << 5);
        if (2 <= v15) { // branch-flip
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v12 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a1,8);
          if (!v12) {
label_106296e44:
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,a1);
            while( true ) {
              v20 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v18);
              v15 = SUB168(v20,8);
              v14 = SUB168(v20,0);
label_106296e5c:
              __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdNvYBZ_NtNtB8_3cmp10PartialOrd2ltINtNtCshxvaOLs88l5_5alloc3vec3VecBZ_EEB13_(v14,v15,&v11);
              v19 = v18;
label_106296c18:
              __RINvMsd_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_E8dedup_byNCNvB2_5dedup0EBN_(v7);
              v15 = v26;
              v22 = v26;
              memcpy(&v6,&v7,0x10);
              memcpy(&v20,&v6,0x10);
              memcpy(&v21,&v25,0x10);
              *(unsigned long *)v6 = SUB168(*(unsigned __int128 *)v7,0);
              v13 = (unsigned long)*(unsigned long *)v6;
              *(unsigned long *)&v6[8] = SUB168(*(unsigned __int128 *)v7,8);
              v9 = *(unsigned long *)&v6[8];
              v14 = (char *)*(unsigned long *)v6;
              if (v26 <= 1) {
                v9 = v26;
                v14 = v19;
              }
              memcpy(&v6,&v20,0x10);
              if (!v9) break;
              v18 = (char *)(v9 << 5);
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v23 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v18,8);
              if (v23) {
                v16 = 0;
                v17 = v9;
                do {
                  v20 = ((char (*)[16])&v14[v16])[1];
                  *(char (*)[16])(v23 + v16) = *(char (*)[16])&v14[v16];
                  ((char (*)[16])(v23 + v16))[1] = v20;
                  v16 += 0x20;
                  v17 -= 1;
                } while (v17);
label_106296ccc:
                v37 = v23 + v9 * 0x20;
                v38 = &v9;
                v32 = 0;
                v24 = v9;
                __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1G_8adapters6filter6FilterINtNtB2I_6copied6CopiedINtNtNtB1I_5slice4iter4IterBJ_EENCNvMsj_NtBL_3dagNtB4c_10HistoryDag15minimal_version0EEBN_(v8,&v10);
                v26 = v32;
                memcpy(&v7,&v8,0x10);
                memcpy(&v20,&v7,0x10);
                memcpy(&v25,&v31,0x10);
                *(unsigned long *)v7 = SUB168(*(unsigned __int128 *)v8,0);
                *(unsigned long *)&v7[8] = SUB168(*(unsigned __int128 *)v8,8);
                if (v32 <= 1) {
                  *(unsigned long *)&v7[8] = v32;
                  *(char **)v7 = v7;
                }
                if (2 <= *(unsigned long *)&v7[8]) {
                  if (0x15 <= *(unsigned long *)&v7[8]) // branch-flip
                    __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdNvYBZ_NtNtB8_3cmp10PartialOrd2ltINtNtCshxvaOLs88l5_5alloc3vec3VecBZ_EEB13_(*(char **)v7,*(unsigned long *)&v7[8],&v11);
                  else {
                    __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNvYB1m_NtNtBa_3cmp10PartialOrd2ltEB1q_(*(char **)v7,*(unsigned long *)&v7[8],1,&v11);
                  }
                }
                __RINvMsd_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_E8dedup_byNCNvB2_5dedup0EBN_(v7);
                *(char (*)[16])&a0[1] = *(unsigned __int128 *)v7;
                *(char (*)[16])&a0[3] = *(unsigned __int128 *)v25;
                a0[5] = v26;
                if (v9)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,v9 << 5,8);
                *a0 = 0;
                if (v15 <= 1)
                  return;
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v15 << 5,8);
                return;
              }
            }
            v23 = 8;
            goto label_106296ccc;
          }
          memcpy(v12,v2,(unsigned long)a1);
          a0[5] = v15;
          a0[1] = (unsigned long)v12;
          v16 = 8;
        }
        else {
          memcpy(&a0[1],v2,(unsigned long)a1);
          v16 = 0x20;
        }
        *(unsigned long *)((long)a0 + v16 + 8) = v15;
        *a0 = 0;
        return;
      }
    }
    else {
label_106296d70:
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("a loaded history dag stores its deltas in the history schema tablesinternal error: entered unreachable code: timeline existence was checked before staging the epochhistory dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x43,0x10994ba08);
    }
label_106296d88:
    v32 = v26;
    v33 = v27;
    v34 = v28;
    v35 = v29;
    v36 = v30;
    memcpy(&v8,&v7,0x10);
    memcpy(&v31,&v25,0x10);
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valueinternal error: entered unreachable code: invalid Once state",0x2b,v8,0x10994d440,0x10994d1e8);
  }
  *(unsigned long *)&v8[8] = (unsigned long)__RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
  *(unsigned long *)v8 = (unsigned long)a2;
  v13 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10943ca29,v8);
label_106296b80:
  *a0 = 1;
  a0[1] = v13;
  return;
}
