// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::sleep_inhibitor::SleepInhibitor>::acquire
// Address: 0x101e120ec; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCsf6Ugp14WWaS_9delta_app15sleep_inhibitorNtB4_14SleepInhibitor7acquire(mut a0: *mut struct_107, mut a1: u64) -> *mut i64
{
  let mut v1: i64; // x10
  let mut v2: i64; // x12 | x9
  let mut v3: bool; // tmp
  let mut v4: *mut *const (); // pc
  let mut v5: i64; // stack - 0x38 | x8
  let mut v6: i64; // tmp_ldxn | x12 | x8 | x9
  let mut v7: *mut i64; // x1
  let mut v8: *mut i64; // x19
  let mut v9: u64; // stack - 0x30
  let mut v10: i64; // stack - 0x28 | x8
  
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App7windows(&mut v5,a1);
  __RNvMsi_NtCs5IxHEF41lnq_15futures_channel4mpscINtB5_15UnboundedSenderNtNtCsf6Ugp14WWaS_9delta_app15sleep_inhibitor7CommandE10do_send_nbB18_(&mut (*a0).field_0x8,2,v10 != 0);
  if v5 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v5 * 0x28,8);
  }
  v8 = (*a0).field_0x0;
  LOAcquire();
  v8[2] = v8[2] + 1;
  LORelease();
  __RNvMsi_NtCs5IxHEF41lnq_15futures_channel4mpscINtB5_15UnboundedSenderNtNtCsf6Ugp14WWaS_9delta_app15sleep_inhibitor7CommandE10do_send_nbB18_(&mut (*a0).field_0x8,0);
  v7 = (*a0).field_0x8;
  if v7 != core::ptr::null_mut__ {
    v6 = v7[5];
    loop {
      if v6 == 0x3fffffffffffffff {
        __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_cannot_clone__Sender_____too_many_outstanding_sendersConnectionRefusedConnectionResetHostUnreachableNetworkUnreachableConnectionAbortedNotConnectedAddrInUseNetworkDownBrokenPipeAlreadyExistsWouldBlockNotADirectoryIsADirectoryDirectoryNotEmptyReadOnlyFilesystemFilesystemLoopStaleNetworkFileHandleInvalidInputInvalidDataWriteZeroStorageFullNotSeekableQuotaExceededFileTooLargeResourceBusyExecutableFileBusyCrossesDevicesTooManyLinksInvalidFilenameArgumentListTooLongInterruptedUnsupportedUnexpectedEofOutOfMemoryInProgressOtherUncategorizedInvalidEncodingInvalidLengthdescription___is_deprecated__use_Display_,0x35,0x1095fcc00);
        v4 = SoftwareBreakpoint(1,0x101e121dc) as *mut *const (); // jump-as-call, return-dupe
        return (*v4)() as *mut i64;
      }
      v1 = v6 + 1;
      v2 = v7[5];
      v3 = v2 != v6;
      v6 = v2;
      if !(v3) {
        break;
      }
    }
    v7[5] = v1;
    v6 = *v7;
    *v7 = v6 + 1;
    if v6 < 0 {
      v4 = SoftwareBreakpoint(1,0x101e121dc) as *mut *const ();
      return (*v4)() as *mut i64;
    }
  }
  v6 = *v8;
  *v8 = v6 + 1;
  if 0 <= v6 {
    return v8;
  }
  v4 = SoftwareBreakpoint(1,0x101e121dc) as *mut *const ();
  return (*v4)() as *mut i64;
}
