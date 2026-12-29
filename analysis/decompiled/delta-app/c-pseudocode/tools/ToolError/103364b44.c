// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <tools::ToolError>::message::<&str>
// Address: 0x103364b44; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

undefined16 __RINvMs_CsjRfj4QlNGuc_5toolsNtB5_9ToolError7messageReEB5_(unsigned long a0,void *a1,unsigned long a2)
{
  unsigned long v1; // stack - 0x48 | stack - 0x58 | x19 | x2
  char v2 [16]; // x1:x0 | x20
  unsigned long v3; // x23
  void *v4; // stack - 0x50 | x0 | x21
  unsigned long v5; // stack - 0x48 | stack - 0x58 | x19 | x2
  
  if (0 <= (long)a2) goto label_103364b74;
  v3 = 0;
  while( true ) {
    *(unsigned __int128 *)v2 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v3,a2);
    a1 = SUB168(*(unsigned __int128 *)v2,8);
    a0 = SUB168(*(unsigned __int128 *)v2,0);
label_103364b74:
    if (!a2) break;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v3 = 1;
    v4 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1);
    if (v4) {
      memcpy(v4,a1,a2);
      v1 = a2; // return-dupe
      v5 = a2;
      *(unsigned long *)v2 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECsjRfj4QlNGuc_5tools(&v1);
      *(unsigned long *)&v2[8] = a0;
      return *(unsigned __int128 *)v2;
    }
  }
  v4 = (void *)0x1;
  v1 = a2;
  v5 = a2;
  *(unsigned long *)v2 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECsjRfj4QlNGuc_5tools(&v1);
  *(unsigned long *)&v2[8] = a0;
  return *(unsigned __int128 *)v2;
}
