// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread_view::runner_selector::RunnerSelector>::new
// Address: 0x102a2f464; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs0_NtCs8IpwkmZUuEM_11thread_view15runner_selectorNtB5_14RunnerSelector3new(void *a0,void *a1,long a2,void *a3,unsigned long *a4)
{
  char v1 [16]; // q1 | stack - 0x14a1 | stack - 0x14a8 | stack - 0x14b0 | x1:x0
  char v2; // stack - 0x1460 | w25
  unsigned long v3; // d0 | stack - 0x1500
  unsigned long v4; // d0 | stack - 0x14f0
  long v5; // stack - 0x1490 | x8
  struct_116 *v6; // x0
  unsigned long *v7; // x0 | x22
  long v8; // tmp_ldxn | x8
  unsigned long v9; // x24
  unsigned long v10; // stack - 0x1468 | x26
  long v11; // x27
  unsigned long v12; // d8
  unsigned __int128 v13; // x1:x0
  unsigned long v14; // q0 | stack - 0x14f8
  unsigned long v15; // q0 | stack - 0x14e8
  unsigned long v16; // d1 | stack - 0x14e0
  unsigned long v17; // q1 | stack - 0x14d8
  unsigned long v18; // d1 | stack - 0x14d0
  unsigned long v19; // q1 | stack - 0x14c8
  char v20 [16]; // d0 | q0 | stack - 0x145f | stack - 0x14c0
  unsigned long v21; // d1 | stack - 0x144f | stack - 0x14b0
  undefined7 v22; // stack - 0x1447 | stack - 0x14a8
  char v23; // stack - 0x1440 | stack - 0x14a1
  undefined7 v24; // stack - 0x143f | stack - 0x14a0
  long v25; // stack - 0x1488 | x8
  unsigned long v26; // stack - 0x1480 | x1
  unsigned long v27; // stack - 0x1478 | x2
  unsigned long v28; // stack - 0x1470 | x0
  unsigned long v29; // stack - 0x1468 | x26
  char v30; // stack - 0x1460 | w25
  char v31 [16]; // q0 | stack - 0x145f | stack - 0x14c0
  unsigned long v32; // d1 | stack - 0x144f | stack - 0x14b0
  undefined7 v33; // stack - 0x1447 | stack - 0x14a8
  char v34; // stack - 0x1440 | stack - 0x14a1
  undefined7 v35; // stack - 0x143f | stack - 0x14a0
  unsigned long v36; // stack - 0x1070
  
  v36 = 0;
  v3 = 0;
  __RINvXNtCs3D23YHuNlAj_7deltadb8gpui_extINtNtNtCsknDSj2gI8Pz_4gpui3app7context7ContextNtNtCs8IpwkmZUuEM_11thread_view15runner_selector14RunnerSelectorEINtB3_10ContextExtB1k_E21observe_delta_changesNCNvMs0_B1m_B1k_3new0EB1o_(&v3,a4,__RNvMs3_NtCsd3o7nXBhynO_6thread7harnessNtB7_6Thread25harness_selection_changes());
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&v4,a1);
  __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread6parent(&v5,a1);
  if (v5 != -1) { // branch-flip
    if (v5 == 3)
      (**(void **)(v25 + 0x20))(v28,v26,v27);
    v12 = a4[1];
    v11 = a4[2];
    v10 = v29;
    v2 = v30;
    memcpy(&v20,&v31,0x10);
    v21 = v32;
    v22 = v33;
    v23 = v34;
    v24 = v35;
  }
  else {
    v12 = a4[1];
    v11 = a4[2];
    v2 = 2;
  }
  if ((v11 == -1) || (v8 = *(long *)(v11 + 8), *(long *)(v11 + 8) = v8 + 1, 0 <= v8)) {
    v9 = *a4;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v6 = (struct_116 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,8);
    if (v6) { // branch-flip
      v6->field_0x0 = v4;
      v6->field_0x8 = v15;
      v6->field_0x10 = v16;
      v6->field_0x18 = v17;
      v6->field_0x20 = v18;
      v6->field_0x28 = v19;
      memcpy(&v1[8],&v22,7);
      *(unsigned long *)v1 = v21;
      v1[0xf] = v23;
      *(unsigned long *)v6->field_0x39 = *(unsigned long *)v20;
      *(unsigned long *)&v6->field_0x39[8] = *(unsigned long *)&v20[8];
      v8 = ((long *)a3)[2];
      v6->field_0x30 = v10;
      v6->field_0x38 = v2;
      *(char (*)[16])&v6->field_0x39[0x10] = *(unsigned __int128 *)v1;
      v6->field_0x58 = CONCAT71(v24,v23);
      v6->field_0x60 = v12;
      v6->field_0x68 = v11;
      *(char (*)[16])&v6[1] = *(char (*)[16])&a4[3];
      *(unsigned __int128 *)v1 = (*((void **)a3)[0x29])(a2 + (v8 - 1U & 0xfffffffffffffff0U) + 0x10,v9,v6,0x109657968);
      v13 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8IpwkmZUuEM_11thread_view15runner_selector14RunnerSelectorE14observe_globalNtNtCs5yj3heXl1W2_12delta_common13feature_flags12FeatureFlagsNCNvMs0_BV_BT_3news1_0EBX_(a4);
      memcpy(&v5,a1,0x1420);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v7 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8);
      if (v7) {
        v7[2] = 0;
        v7[3] = 0;
        *v7 = 1;
        v7[1] = 1;
        memcpy(a0,&v5,0x1420);
        ((long *)a0)[0x286] = a2;
        ((void **)a0)[0x287] = a3;
        ((unsigned long *)a0)[0x289] = 0;
        ((unsigned long **)a0)[0x288] = v7;
        ((unsigned short *)a0)[0xa3c] = 0xff00;
        ((unsigned long *)a0)[0x284] = v3;
        ((unsigned long *)a0)[0x285] = v14;
        ((unsigned long *)a0)[0x28b] = SUB168(*(unsigned __int128 *)v1,0);
        ((unsigned long *)a0)[0x28c] = SUB168(*(unsigned __int128 *)v1,8);
        ((unsigned long *)a0)[0x28d] = SUB168(v13,0);
        ((unsigned long *)a0)[0x28e] = SUB168(v13,8);
        return;
      }
    }
    else {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x80);
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40);
  }
  (*(void *)SoftwareBreakpoint(1,0x102a2f6a4))(); // jump-as-call
  return;
}
