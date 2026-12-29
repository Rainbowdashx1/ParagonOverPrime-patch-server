// Entry: 1415034c0
// Requested addresses: 1415034c0
// Status: ok

void FUN_1415034c0(undefined8 param_1,char param_2)

{
  int iVar1;
  int iVar2;
  longlong lVar3;
  short *psVar4;
  int iVar5;
  longlong lStack_18;
  undefined8 uStack_10;
  
  psVar4 = (short *)&UNK_144b7e638;
  if (param_2 != '\0') {
    psVar4 = (short *)&UNK_144b7e5f8;
  }
  iVar1 = 0;
  lStack_18 = 0;
  uStack_10 = 0;
  if (*psVar4 != 0) {
    lVar3 = -1;
    do {
      lVar3 = lVar3 + 1;
    } while (psVar4[lVar3] != 0);
    iVar2 = (int)lVar3 + 1;
    iVar5 = 0;
    if (0 < iVar2) {
      FUN_140813ba0(&lStack_18,iVar2);
      iVar1 = (int)uStack_10;
      iVar5 = uStack_10._4_4_;
    }
    uStack_10 = CONCAT44(uStack_10._4_4_,iVar2 + iVar1);
    if (iVar5 < iVar2 + iVar1) {
      FUN_1408136b0(&lStack_18);
    }
    FUN_141c6cfd0(lStack_18,psVar4,(longlong)iVar2 * 2);
  }
  FUN_141a6e0c0(param_1,&lStack_18);
  FUN_141502f00(param_1,param_2);
  if (lStack_18 != 0) {
    FUN_141ca4720();
  }
  return;
}


