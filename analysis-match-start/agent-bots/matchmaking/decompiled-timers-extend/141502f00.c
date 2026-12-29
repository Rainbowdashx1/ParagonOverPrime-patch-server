// Entry: 141502f00
// Requested addresses: 141502f00
// Status: ok

void FUN_141502f00(undefined8 param_1,char param_2)

{
  int iVar1;
  undefined8 uVar2;
  int iVar3;
  longlong lVar4;
  short *psVar5;
  int iVar6;
  int iVar7;
  longlong lStack_38;
  undefined8 uStack_30;
  undefined8 uStack_28;
  int iStack_20;
  undefined4 uStack_1c;
  
  psVar5 = (short *)&UNK_144b7e6b8;
  if (param_2 != '\0') {
    psVar5 = (short *)&UNK_144b7e678;
  }
  lVar4 = 0;
  lStack_38 = 0;
  iVar7 = 0;
  uStack_30 = 0;
  if (*psVar5 != 0) {
    lVar4 = -1;
    do {
      lVar4 = lVar4 + 1;
    } while (psVar5[lVar4] != 0);
    iVar3 = (int)lVar4 + 1;
    iVar1 = 0;
    iVar6 = iVar7;
    if (0 < iVar3) {
      FUN_140813ba0(&lStack_38,iVar3);
      iVar1 = uStack_30._4_4_;
      iVar6 = (int)uStack_30;
    }
    iVar7 = iVar6 + iVar3;
    uStack_30 = CONCAT44(uStack_30._4_4_,iVar7);
    if (iVar1 < iVar7) {
      FUN_1408136b0(&lStack_38,iVar6);
      iVar7 = (int)uStack_30;
    }
    lVar4 = lStack_38;
    FUN_141c6cfd0(lStack_38,psVar5,(longlong)iVar3 * 2);
  }
  uStack_28 = 0;
  iStack_20 = iVar7;
  if (iVar7 == 0) {
    uStack_1c = 0;
  }
  else {
    FUN_1408132f0(&uStack_28,iVar7,0);
    func_0x0001443f7454(uStack_28,lVar4,(longlong)iVar7 * 2);
  }
  uVar2 = func_0x00014149cf20(param_1);
  FUN_1414c1bc0(uVar2,&uStack_28,3);
  if (lVar4 != 0) {
    FUN_141ca4720(lVar4);
  }
  return;
}


