// Entry: 1414fa990
// Status: ok

void FUN_1414fa990(undefined8 param_1,byte param_2)

{
  undefined8 uVar1;
  undefined8 *puVar2;
  longlong lVar3;
  int iVar4;
  undefined1 auStackX_18 [16];
  longlong lStack_18;
  undefined8 uStack_10;
  
  if ((param_2 - 4 & 0xfd) == 0) {
    uVar1 = FUN_141a5bcd0();
    puVar2 = (undefined8 *)FUN_141d7df70(auStackX_18,&UNK_144b7d0d8,1);
    lVar3 = FUN_141a48be0(*puVar2);
    lStack_18 = 0;
    uStack_10 = 0;
    FUN_140813ba0(&lStack_18,0xe);
    iVar4 = (int)uStack_10 + 0xe;
    uStack_10 = CONCAT44(uStack_10._4_4_,iVar4);
    if (uStack_10._4_4_ < iVar4) {
      FUN_1408136b0(&lStack_18);
    }
    FUN_1408b88b0(lStack_18,0xe,&UNK_144b7bd38,0xe,0x3f);
    FUN_141d9d5e0(*(undefined8 *)(lVar3 + 0x28),&lStack_18,(double)param_2);
    if (lStack_18 != 0) {
      FUN_141ca4720();
    }
    FUN_141a71cf0(uVar1,lVar3);
  }
  return;
}


