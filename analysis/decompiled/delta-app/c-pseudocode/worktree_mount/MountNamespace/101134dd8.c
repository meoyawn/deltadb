// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <worktree_mount::MountNamespace>::new::<thread::ThreadId>
// Address: 0x101134dd8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RINvMCs22YO9kUvf1T_14worktree_mountNtB3_14MountNamespace3newNtCsd3o7nXBhynO_6thread8ThreadIdECs8hsSsqM5tuH_9delta_app(void)
{
  unsigned long *v1; // x0 | x21 | x23
  long v2; // stack - 0x58 | x1
  unsigned long *v3; // x0 | x21 | x23
  undefined8 v4; // x0
  long v5; // x1 | x22
  unsigned __int128 v6; // x1:x0
  void *v7; // stack - 0x50 | x20
  unsigned long v8; // stack - 0x48 | x1 | x19
  
  __RINvCs22YO9kUvf1T_14worktree_mount18directory_name_forNtCsd3o7nXBhynO_6thread8ThreadIdECs8hsSsqM5tuH_9delta_app(&v2);
  v6 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v8);
  v5 = SUB168(v6,8);
  v3 = SUB168(v6,0);
  v1 = v3;
  if (v5) {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v1 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v5,v3);
  }
  if (!v1)
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v3,v5); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  *v1 = 1;
  v1[1] = 1;
  memcpy(&v1[2],v7,v8);
  if (v2)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v2,1);
  v4 = (unsigned long)v1;
  return v4;
}
