// Requested: 141261367
// Entry: 141261367
// End: 141261427
// Status: ok

longlong FUN_141261367(void)

{
  longlong lVar1;
  longlong lVar2;
  longlong unaff_RSI;
  undefined8 unaff_RDI;
  undefined8 uStack0000000000000050;
  
  FUN_1408136b0(&uStack0000000000000050);
  FUN_141c6cfd0(uStack0000000000000050,&UNK_144ae3ea8,0x1e);
  lVar1 = FUN_1416162f0();
  if (lVar1 != 0) {
    lVar2 = FUN_141baed60();
    if ((*(int *)(lVar2 + 0x38) <= *(int *)(*(longlong *)(lVar1 + 0x10) + 0x38)) &&
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar1 + 0x10) + 0x30) + (longlong)*(int *)(lVar2 + 0x38) * 8)
        == lVar2 + 0x30)) {
      *(undefined8 *)(lVar1 + 0x330) = *(undefined8 *)(unaff_RSI + 200);
      *(undefined8 *)(lVar1 + 0x328) = unaff_RDI;
      return lVar1;
    }
  }
  return 0;
}

