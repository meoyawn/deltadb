// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::credentials_provider::global
// Address: 0x101e9df6c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

undefined16 __RNvNtCsf6Ugp14WWaS_9delta_app20credentials_provider6global(void)
{
  unsigned int v1 [2]; // stack - 0x40 | w8
  bool v2; // tmpzr | w19 | zr
  char v3 [16]; // x1:x0
  unsigned long v4; // x1
  long v5; // stack - 0x38 | x1
  char *v6; // stack - 0x30 | x0
  long v7; // stack - 0x28 | x8
  
  __RNvNvNtCs82bWklYMk3w_3std3env3var5inner(v1,"DELTA_FIRST_RUNdirectory has no existing ancestordirectory has no namethe database directory argument is set once at startupmanaged-repositories",0xf);
  if (v1[0] & 1) { // branch-flip
    if (0xfffffffffffffffe <= (unsigned long)(v5 - 1U)) // branch-flip
      v2 = 0;
    else {
      v2 = 0;
label_101e9dfe8:
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v5,1);
    }
  }
  else {
    if (v7) { // branch-flip
      if (v7 != 1) // branch-flip
        v2 = 1;
      else {
        v2 = *v6 != '0';
      }
    }
    else {
      v2 = 0;
    }
    if (v5) goto label_101e9dfe8;
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  *(unsigned long **)v3 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
  if (v2) {
    if (!*(unsigned long **)v3)
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
    v4 = 0x1095fab48;
  }
  else {
    if (!*(unsigned long **)v3) {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
    }
    v4 = 0x1095fab18;
  }
  **(unsigned long **)v3 = 1;
  (*(unsigned long **)v3)[1] = 1;
  *(unsigned long *)&v3[8] = v4;
  return *(unsigned __int128 *)v3;
}
