// Entry: 14143bf00
// Status: ok

void thunk_FUN_141436a90(undefined8 *param_1)

{
  int iVar1;
  int iVar2;
  int iVar3;
  longlong lVar4;
  short *psVar5;
  undefined8 uStack_18;
  undefined8 uStack_10;
  
  if (*(int *)(param_1[1] + 0xd0) == 0) {
    psVar5 = (short *)&DAT_1444f7a80;
  }
  else {
    psVar5 = *(short **)(param_1[1] + 200);
  }
  uStack_18 = 0;
  uStack_10 = 0;
  if ((psVar5 != (short *)0x0) && (*psVar5 != 0)) {
    lVar4 = -1;
    do {
      lVar4 = lVar4 + 1;
    } while (psVar5[lVar4] != 0);
    iVar3 = (int)lVar4 + 1;
    iVar2 = 0;
    iVar1 = 0;
    if (0 < iVar3) {
      FUN_140813ba0(&uStack_18,iVar3);
      iVar2 = (int)uStack_10;
      iVar1 = uStack_10._4_4_;
    }
    uStack_10 = CONCAT44(uStack_10._4_4_,iVar2 + iVar3);
    if (iVar1 < iVar2 + iVar3) {
      FUN_1408136b0(&uStack_18);
    }
    FUN_141c6cfd0(uStack_18,psVar5,(longlong)iVar3 * 2);
  }
  FUN_14175bfb0(*param_1,&uStack_18,0,2,0);
  return;
}


