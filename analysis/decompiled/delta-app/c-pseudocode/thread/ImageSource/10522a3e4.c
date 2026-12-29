// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::ImageSource>::load
// Address: 0x10522a3e4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_Csd3o7nXBhynO_6threadNtB4_11ImageSource4load(struct_93 *a0,unsigned long a1)
{
  char v1 [16]; // q0 | stack - 0x40
  long v2; // tmp_ldxn | x8
  struct_95 *v3; // x0
  struct_94 *v4; // x0
  long *v5; // x19
  unsigned long v6; // x20
  unsigned __int128 v7; // x1:x0
  unsigned int v8; // stack - 0x30 | w9
  
  if (a0->field_0x0 != '\x01') { // branch-flip
    *(unsigned __int128 *)v1 = *(char (*)[16])a0->field_0x1;
    v8 = *(unsigned int *)((long)&a0->field_0x10 + 1);
    v7 = __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext9load_blob(a1,v1);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v4 = (struct_94 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8);
    if (v4) {
      v4->field_0x0 = SUB168(v7,0);
      v4->field_0x8 = SUB168(v7,8);
      v4->field_0x20 = 0;
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
  }
  else {
    v5 = a0->field_0x8;
    v2 = *v5;
    *v5 = v2 + 1;
    if (v2 < 0) {
      (*(void *)SoftwareBreakpoint(1,0x10522a4c0))(); // jump-as-call, return-dupe
      return;
    }
    v6 = a0->field_0x10;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v3 = (struct_95 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8);
    if (v3) {
      v3->field_0x0 = v5;
      v3->field_0x8 = v6;
      v3->field_0x10 = 0;
      return;
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
  (*(void *)SoftwareBreakpoint(1,0x10522a4c0))();
  return;
}
