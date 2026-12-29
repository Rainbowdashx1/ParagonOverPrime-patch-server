// Requested: 1412612da
// Entry: 1412612da
// End: 141261366
// Status: ok

longlong FUN_1412612da(void)

{
  int iVar1;
  undefined8 uVar2;
  longlong lVar3;
  longlong lVar4;
  longlong unaff_RSI;
  undefined8 unaff_RDI;
  undefined8 uStack0000000000000040;
  int iStack0000000000000048;
  int iStack000000000000004c;
  undefined8 uStack0000000000000050;
  int iStack0000000000000058;
  int iStack000000000000005c;
  
  uVar2 = FUN_1415cb6b0();
  *(undefined8 *)(unaff_RSI + 200) = uVar2;
  uStack0000000000000040 = 0;
  _iStack0000000000000048 = 0;
  FUN_140813ba0(&uStack0000000000000040,8);
  iVar1 = iStack0000000000000048 + 8;
  _iStack0000000000000048 = CONCAT44(iStack000000000000004c,iVar1);
  if (iStack000000000000004c < iVar1) {
    FUN_1408136b0(&uStack0000000000000040);
  }
  FUN_141c6cfd0(uStack0000000000000040,&UNK_144ae3e98,0x10);
  uStack0000000000000050 = 0;
  _iStack0000000000000058 = 0;
  FUN_140813ba0(&uStack0000000000000050,0xf);
  iVar1 = iStack0000000000000058 + 0xf;
  _iStack0000000000000058 = CONCAT44(iStack000000000000005c,iVar1);
  if (iStack000000000000005c < iVar1) {
    FUN_1408136b0(&uStack0000000000000050);
  }
  FUN_141c6cfd0(uStack0000000000000050,&UNK_144ae3ea8,0x1e);
  lVar3 = FUN_1416162f0();
  if (lVar3 != 0) {
    lVar4 = FUN_141baed60();
    if ((*(int *)(lVar4 + 0x38) <= *(int *)(*(longlong *)(lVar3 + 0x10) + 0x38)) &&
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar3 + 0x10) + 0x30) + (longlong)*(int *)(lVar4 + 0x38) * 8)
        == lVar4 + 0x30)) {
      *(undefined8 *)(lVar3 + 0x330) = *(undefined8 *)(unaff_RSI + 200);
      *(undefined8 *)(lVar3 + 0x328) = unaff_RDI;
      return lVar3;
    }
  }
  return 0;
}

