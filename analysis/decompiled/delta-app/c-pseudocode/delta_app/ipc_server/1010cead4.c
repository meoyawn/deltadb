// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::ipc_server::watch_output::overflow
// Address: 0x1010cead4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtNtCs8hsSsqM5tuH_9delta_app10ipc_server12watch_output8overflow(unsigned long *a0,void *a1,unsigned long a2)
{
  void *v1; // x0 | x20
  unsigned long *v2; // x8
  unsigned long v3; // x22
  
  if (0 <= (long)a2) goto label_1010ceb00;
  v3 = 0;
  while( true ) {
    a1 = (void *)__RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v3,a2);
    a0 = v2;
label_1010ceb00:
    if (!a2) break;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v3 = 1;
    v1 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1);
    if (v1) {
      memcpy(v1,a1,a2);
label_1010ceb40:
      *(char *)&a0[4] = 0xc;
      a0[2] = (unsigned long)v1;
      a0[3] = a2;
      *a0 = 0x800000000000000b;
      a0[1] = a2;
      return;
    }
  }
  v1 = (void *)0x1;
  goto label_1010ceb40;
}
