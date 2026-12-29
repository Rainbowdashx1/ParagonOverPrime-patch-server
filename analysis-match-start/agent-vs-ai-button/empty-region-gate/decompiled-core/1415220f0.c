// Entry: 1415220f0
// Requested addresses: 1415220f0
// Status: ok

void FUN_1415220f0(undefined8 *param_1)

{
  longlong lVar1;
  longlong lVar2;
  int iVar3;
  longlong lStack_28;
  undefined8 uStack_20;
  undefined8 uStack_18;
  int iStack_10;
  undefined4 uStack_c;
  
  lVar1 = FUN_14361e4a0(*param_1,0);
  if (lVar1 != 0) {
    lVar2 = FUN_141adcbd0();
    if ((*(int *)(lVar2 + 0x38) <= *(int *)(*(longlong *)(lVar1 + 0x10) + 0x38)) &&
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar1 + 0x10) + 0x30) + (longlong)*(int *)(lVar2 + 0x38) * 8)
        == lVar2 + 0x30)) {
      lVar2 = FUN_14153d080(*param_1);
      FUN_140be68a0(lVar2 + 0x1d8,0);
      lVar2 = FUN_14153d080(*param_1);
      FUN_140be68a0(lVar2 + 0x1e8,0);
      lStack_28 = 0;
      uStack_20 = 0;
      FUN_140813ba0(&lStack_28,8);
      iVar3 = (int)uStack_20 + 8;
      uStack_20 = CONCAT44(uStack_20._4_4_,iVar3);
      if (uStack_20._4_4_ < iVar3) {
        FUN_1408136b0(&lStack_28);
        iVar3 = (int)uStack_20;
      }
      lVar2 = lStack_28;
      FUN_141c6cfd0(lStack_28,&UNK_144b81b20,0x10);
      uStack_18 = 0;
      iStack_10 = iVar3;
      if (iVar3 == 0) {
        uStack_c = 0;
      }
      else {
        FUN_1408132f0(&uStack_18,iVar3,0);
        func_0x0001443f7454(uStack_18,lVar2,(longlong)iVar3 * 2);
      }
      FUN_14175bfb0(lVar1,&uStack_18,0,0,0);
      if (lVar2 != 0) {
        FUN_141ca4720(lVar2);
      }
    }
  }
  return;
}


