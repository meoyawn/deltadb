// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread_view::mention_editor::MentionEditor>::diff
// Address: 0x1029c4508; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCs8IpwkmZUuEM_11thread_view14mention_editorNtB2_13MentionEditor4diff(unsigned long *a0,unsigned long a1,struct_108 *a2)
{
  unsigned char v1; // stack - 0x78 | w21
  char v2 [16]; // q1 | stack - 0x50
  char v3; // stack - 0x70
  char (*v4)[16]; // x0 | x22
  char v5 [16]; // d0 | q0
  unsigned long v6; // d0 | q0 | stack - 0x63 | stack - 0x6f
  unsigned long v7; // q0 | stack - 0x5b
  undefined7 v8; // stack - 0x77
  undefined7 v9; // stack - 0x6f
  char v10; // stack - 0x68
  unsigned int v11; // stack - 0x67 | w8
  undefined3 v12; // stack - 0x63
  undefined5 v13; // stack - 0x60
  undefined3 v14; // stack - 0x5b
  undefined5 v15; // stack - 0x58
  undefined3 v16; // stack - 0x53
  char v17 [16]; // q2 | stack - 0x40
  
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v2);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v4 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8);
  if (!v4)
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  *(unsigned long *)&v5[8] = 1;
  *(unsigned long *)v5 = 1;
  *v4 = *(unsigned __int128 *)v5;
  v4[1] = *(unsigned __int128 *)v2;
  v4[2] = *(unsigned __int128 *)v17;
  v1 = a2->field_0x0;
  if (3 <= v1) {
    if (v1 != 3) { // branch-flip
      if (v1 != 4) // branch-flip
        (*(void *)*a2->field_0x8)(&v3,&a2[1],a2->field_0x10,a2->field_0x18);
      else {
        __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecTNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelNtCsd3o7nXBhynO_6thread18FollowedBranchBaseEENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8IpwkmZUuEM_11thread_view(&v3,&a2->field_0x8);
      }
    }
    else {
      v6 = *(unsigned long *)((long)&a2->field_0x10 + 5);
      v7 = *(unsigned long *)((long)&a2->field_0x18 + 5);
      v13 = (undefined5)((unsigned long)v6 >> 0x18);
      v12 = (undefined3)v6;
      v15 = (undefined5)((unsigned long)v7 >> 0x18);
      v14 = (undefined3)v7;
      v6 = *(unsigned long *)((long)&a2->field_0x8 + 1);
      v3 = (char)((unsigned long)*(unsigned long *)a2->field_0x1 >> 0x38);
      v8 = (undefined7)*(unsigned long *)a2->field_0x1;
      v10 = (char)((unsigned long)v6 >> 0x38);
      v9 = (undefined7)v6;
      v11 = *(unsigned int *)((long)&a2->field_0x10 + 1);
    }
  }
  a0[5] = (unsigned long)v4;
  a0[6] = 0x109653038;
  a0[4] = CONCAT35(v16,v15);
  *a0 = CONCAT71(v8,v1);
  a0[1] = CONCAT71(v9,v3);
  a0[2] = CONCAT35(v12,CONCAT41(v11,v10));
  a0[3] = CONCAT35(v14,v13);
  return;
}
