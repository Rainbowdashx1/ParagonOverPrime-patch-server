// Entry: 14187bd40
// Requested addresses: 14187bd8e
// Status: ok

void FUN_14187bd40(void)

{
  longlong lVar1;
  longlong lVar2;
  longlong unaff_RSI;
  longlong unaff_RDI;
  
  lVar1 = *(longlong *)(unaff_RDI + 0x228);
  if (lVar1 != 0) {
    lVar2 = FUN_141aef960();
    if ((((*(int *)(lVar2 + 0x38) <= *(int *)(*(longlong *)(lVar1 + 0x10) + 0x38)) &&
         (*(longlong *)
           (*(longlong *)(*(longlong *)(lVar1 + 0x10) + 0x30) + (longlong)*(int *)(lVar2 + 0x38) * 8
           ) == lVar2 + 0x30)) && (*(char *)(lVar1 + 0x459) == '\0')) &&
       (*(char *)(unaff_RSI + 0x2b0) == '\0')) {
      FUN_141ae0860();
    }
  }
  return;
}


