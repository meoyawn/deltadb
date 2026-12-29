// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_headless::build_context_with_workspace_store
// Address: 0x101929d78; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCsltTK35yF6pL_14delta_headless34build_context_with_workspace_store(struct_61 *a0,void *a1,void *a2,unsigned long a3,long *a4,unsigned long a5,unsigned long *a6,long *a7,unsigned long a8,char (*a9)[16],char a10,void *a11)
{
  long v1; // x10
  long v2; // x12 | x9
  bool v3; // tmp
  unsigned long *v4; // stack - 0x7e0 | x15
  unsigned long *v5; // stack - 0x7d8 | x14
  unsigned short v6; // stack - 0x7f8 | w9
  char (*v7)[16]; // stack + 0x8 | x24
  char v8; // stack + 0x10 | stack - 0x864 | w13 | w8
  long v9; // stack - 0x7b0 | x8
  unsigned int v10; // stack - 0x820
  unsigned long v11; // d1 | stack - 0xb0
  unsigned int v12; // stack - 0x7d0 | w25
  long *v13; // q0 | stack - 0x7c0 | stack - 0x818 | x10
  char v14 [16]; // q0 | stack - 0x90
  long v15; // stack - 0x7c8 | tmp_ldxn | x0 | x11 | x24 | x8 | x9
  unsigned long *v16; // x0 | x1 | x20 | x27 | x8 | x9
  void *v17; // x0 | x20
  long *v18; // x1
  long *v19; // stack - 0x7c0 | stack - 0x818 | stack - 0x820 | x0 | x1 | x21 | x8
  unsigned long v20; // x22 | x8
  long v21; // stack - 0x7b8 | stack - 0x810 | x12 | x9
  long *v22; // stack - 0x818 | stack - 0x848 | x1 | x10 | x21 | x4
  unsigned long *v23; // stack - 0x7f0 | x11
  unsigned long v24; // stack + 0x0 | stack - 0x800 | stack - 0x870 | x12 | x14 | x8
  unsigned long v25; // x13 | x14 | x16 | x22 | x8
  unsigned long *v26; // stack - 0x7e8 | x13
  unsigned long *v27; // stack - 0x828 | x20 | x6
  void *v28; // stack + 0x18 | stack - 0x820 | stack - 0x830 | x2 | x23
  unsigned int v29; // stack - 0x7d0 | w25
  unsigned long *v30; // x0 | x27
  unsigned long *v31; // x0 | x28
  long v32; // xzr
  char v33 [16]; // q0 | stack - 0x810 | x1:x0
  unsigned long v34; // q0
  unsigned long v35; // d1
  unsigned long v36; // q1
  unsigned long v37; // stack - 0x850 | x10 | x22 | x3
  long *v38; // stack - 0x848 | x21 | x4 | x8
  void *v39; // stack - 0x830 | x2 | x23 | x8
  unsigned long *v40; // stack - 0x828 | x20 | x6 | x9
  unsigned int v41; // stack - 0x81c
  long v42; // stack - 0x7b8 | stack - 0x810 | x0 | x8
  unsigned long v43; // d0 | stack - 0x808
  unsigned long v44; // d1 | stack - 0x800 | stack - 0xb0 | x12
  unsigned long v45; // q1 | stack - 0x7f8 | stack - 0xa8
  char v46 [16]; // q2 | stack - 0x7f0 | stack - 0xa0
  unsigned long *v47; // stack - 0x7e0 | x15
  unsigned long *v48; // stack - 0x7d8 | x14
  unsigned int v49; // stack - 0x7cc | w22
  long v50; // stack - 0x7c8 | x8
  long *v51; // stack - 0x7c0 | stack - 0x818
  long v52; // stack - 0x7b8 | stack - 0x810 | x8
  void *v53; // stack - 0x7a8 | x9
  unsigned long v54; // q1 | stack - 0xa8
  char v55 [16]; // q2 | stack - 0xa0
  char v56 [16]; // q1 | stack - 0x80
  
  v19 = ((long **)a1)[2];
  v15 = *v19;
  *v19 = v15 + 1;
  if (v15 < 0) {
    (*(void *)SoftwareBreakpoint(1,0x10192a28c))(); // jump-as-call, return-dupe
    return;
  }
  v6 = ((unsigned short *)a1)[0x1c];
  v22 = ((long **)a1)[3];
  v15 = *v22;
  *v22 = v15 + 1;
  if (v15 < 0) {
    (*(void *)SoftwareBreakpoint(1,0x10192a28c))();
    return;
  }
  v33 = *(char (*)[16])((long)a1 + 0x20);
  v15 = *((long **)a1)[5];
  *((long **)a1)[5] = v15 + 1;
  if (v15 < 0) {
    (*(void *)SoftwareBreakpoint(1,0x10192a28c))();
    return;
  }
  v24 = ((unsigned long *)a1)[6];
  v23 = ((unsigned long **)a1)[8];
  v25 = *v23;
  *v23 = v25 + 1;
  if (0xffffffffffffffff <= v25) {
    (*(void *)SoftwareBreakpoint(1,0x10192a28c))();
    return;
  }
  v26 = ((unsigned long **)a1)[9];
  v25 = *v26;
  *v26 = v25 + 1;
  if (0xffffffffffffffff <= v25) {
    (*(void *)SoftwareBreakpoint(1,0x10192a28c))();
    return;
  }
  v4 = ((unsigned long **)a1)[10];
  v5 = ((unsigned long **)a1)[0xb];
  v25 = *v4;
  *v4 = v25 + 1;
  if ((0xffffffffffffffff <= v25) || (v25 = *v5, *v5 = v25 + 1, 0xffffffffffffffff <= v25)) {
    (*(void *)SoftwareBreakpoint(1,0x10192a28c))();
    return;
  }
  v41 = (unsigned int)((unsigned long)v19 >> 0x20);
  v10 = SUB84(v19,0);
  v43 = SUB168(v33,8);
  v42 = SUB168(v33,0);
  v45 = CONCAT62(SUB86(v45,2),v6);
  *(unsigned long *)&v46[8] = (unsigned long)v26;
  *(unsigned long *)v46 = (unsigned long)v23;
  v13 = v22;
  v44 = v24;
  v47 = v4;
  v48 = v5;
  __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore3new(&v9,&v10);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v16 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x140,8);
  if (v16) { // branch-flip
    *v16 = 1;
    v16[1] = 1;
    memcpy(&v16[2],&v9,0x130);
    v28 = a11;
    v15 = *a7;
    *a7 = v15 + 1;
    if (v15 < 0) {
      (*(void *)SoftwareBreakpoint(1,0x10192a28c))();
      return;
    }
    v33 = __RNvMNtCsd3o7nXBhynO_6thread11actor_cacheNtB2_10ActorCache3new(a7);
    v19 = SUB168(v33,8);
    v31 = SUB168(v33,0);
    ((long *)v28)[0xad] = ((long *)v28)[0xad] + 1;
    v27 = ((unsigned long **)v28)[9];
    v22 = v19;
    v30 = v16;
    v37 = a3;
    v38 = a4;
    v39 = a2;
    v40 = a6;
    if (v27[2]) goto label_101929f30;
    v27[2] = 8;
    v25 = v27[5];
    v20 = *(unsigned int *)&v27[6];
    if (v25 <= v20) goto label_101929f50;
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x140);
    v19 = v18;
    v27 = a6;
    v22 = a4;
    v28 = a2;
label_101929f30:
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock19lock_exclusive_slow(&v27[2],v19,0xffffffff);
    v25 = v27[5];
    v20 = *(unsigned int *)&v27[6];
    if (v25 <= v20) {
label_101929f50:
      if (0xfffffffe < v25) {
        __RINvNtCs82bWklYMk3w_3std9panicking11begin_panicReEB4_("SlotMap is fullworktree not foundfile-backed buffer inode must have a file pathdeltadb::client",0xf,0x1095c9568);
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic("readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson.gitHEADETagNoneSome",4,0x107dbb11d,0x1f,s_1095c8bb0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      if (v25 == v27[3])
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc2RcDG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL2_DNtNtB1b_3any3AnyEL_NtNtCsknDSj2gI8Pz_4gpui6window13DispatchPhaseQL1_NtB2b_6WindowQL0_NtNtB2d_3app3AppEEp6OutputuEL_EE8grow_oneB2d_(&v27[3]);
      v16 = (unsigned long *)(v27[4] + v25 * 0x10);
      v29 = 1;
      *v16 = 1;
      *(unsigned int *)&v16[1] = 1;
      v27[5] = v25 + 1;
      *(int *)&v27[6] = (int)v25 + 1;
      goto label_101929f94;
    }
  }
  v16 = (unsigned long *)(v27[4] + v20 * 0x10);
  v29 = *(unsigned int *)&v16[1] | 1;
  *(unsigned int *)&v27[6] = *(unsigned int *)v16;
  *v16 = 1;
  *(unsigned int *)&v16[1] = v29;
  v25 = v20;
label_101929f94:
  v7 = a9;
  ((int *)v27)[0xd] = ((int *)v27)[0xd] + 1;
  v19 = &v27[2];
  if (*v19 == 8) {
    *v19 = v32;
    goto label_101929fb8;
  }
label_10192a298:
  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock21unlock_exclusive_slow(v19,0);
label_101929fb8:
  v8 = a10;
  v24 = a8;
  v15 = ((long *)v28)[9];
  while( true ) {
    v21 = *(long *)(v15 + 8);
    while (v21 != -1) {
      if (v21 < 0) {
        v9 = 0x1095c9060;
        v53 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsltTK35yF6pL_14delta_headless;
        __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109379724,&v9,0x1095c9070);
        (*(void *)SoftwareBreakpoint(1,0x10192a28c))();
        return;
      }
      v1 = v21 + 1;
      v2 = *(long *)(v15 + 8);
      v3 = v2 == v21;
      v21 = v2;
      if (v3) {
        *(long *)(v15 + 8) = v1;
        v52 = SUB168(dat_10774e830,8);
        v21 = v52;
        v51 = SUB168(dat_10774e830,0);
        v19 = v51;
        v12 = v29;
        v49 = (int)v25;
        v50 = v15;
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v11,&v12);
        __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&v13,&v12);
        v41 = (unsigned int)((unsigned long)v28 >> 0x20);
        v10 = SUB84(v28,0);
        *(unsigned __int128 *)v14 = *v7;
        *(unsigned __int128 *)v56 = v7[1];
        v20 = *v31;
        *v31 = v20 + 1;
        if ((0xffffffffffffffff <= v20) || ((v22 && (v15 = *v22, *v22 = v15 + 1, v15 < 0)))) {
          (*(void *)SoftwareBreakpoint(1,0x10192a28c))();
          return;
        }
        __RNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_9Workspace3new(&v9,v14,v31,v22,&v10);
        if (v42 != -1) {
          v15 = *(long *)(v42 + 8);
          *(long *)(v42 + 8) = v15 + -1;
          LORelease();
          if (v15 == 1) {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v42,0x50,8);
          }
        }
        if (((long *)v28)[0x29]) // branch-flip
          v43 = *(unsigned long *)(((long *)v28)[0x28] + ((long *)v28)[0x29] * 8 + -8);
        else {
          v43 = 0;
        }
        v44 = v11;
        v45 = v54;
        memcpy(&v46,&v55,0x10);
        v10 = 5;
        v13 = v19;
        v42 = v21;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v28,&v10);
        v13 = v51;
        v41 = (unsigned int)((unsigned long)v50 >> 0x20);
        v10 = (unsigned int)v50;
        v42 = v52;
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map8EntityIduNtCs6jCfxCDgVeX_10rustc_hash13FxBuildHasherE6insertCsltTK35yF6pL_14delta_headless((long)v28 + 0x58,v29,v25);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v17 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x700,0x10);
        if (!v17) {
          v19 = (long *)__RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x700);
          goto label_10192a298;
        }
        memcpy(v17,&v9,0x700);
        v33 = __RNvMs_NtCsbVEi6q7nGrQ_7slotmap9secondaryINtB4_12SecondaryMapNtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map8EntityIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtCs8Mbv00yxnRz_4core3any3AnyEL_EE6insertCsltTK35yF6pL_14delta_headless((long)v28 + 0x28,v29,v25,v17,0x1095c8c08);
        v16 = SUB168(v33,8);
        v15 = SUB168(v33,0);
        if (v15) {
          if ((void *)*v16)
            (*(void *)*v16)(v15);
          if (v16[1])
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v16[1],v16[2]);
        }
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v28);
        v33 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner((long)v28 + 0x28,v29,v25);
        if ((SUB168(v33,0)) && ((**(void **)(SUB168(v33,8) + 0x18))(&v9), v53 == (void *)0xc9d60661509f9b0 && v9 == -0x7d03343d044ebdfb)) {
          __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a0->field_0x68,SUB168(v33,0) + 0x570);
          v34 = v40[1];
          v35 = v40[2];
          v36 = v40[3];
          a0->field_0x28 = *v40;
          a0->field_0x30 = v34;
          a0->field_0x0 = a1;
          a0->field_0x8 = v39;
          a0->field_0x10 = v37;
          a0->field_0x18 = v38;
          a0->field_0x20 = a5;
          a0->field_0x38 = v35;
          a0->field_0x40 = v36;
          a0->field_0x48 = a7;
          a0->field_0x50 = v31;
          a0->field_0x58 = v22;
          a0->field_0x60 = v24;
          a0->field_0x88 = v30;
          a0->field_0x90 = v29;
          a0->field_0x94 = (int)v25;
          a0->field_0x98 = CONCAT44(v41,v10);
          a0->field_0xa0 = v13;
          a0->field_0xa8 = v42;
          a0->field_0xb0 = v8;
          return;
        }
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic("readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson.gitHEADETagNoneSome",4,0x107dbb11d,0x1f,s_1095c8bb0);
      }
    }
    InstructionSynchronizationBarrier();
  }
}
