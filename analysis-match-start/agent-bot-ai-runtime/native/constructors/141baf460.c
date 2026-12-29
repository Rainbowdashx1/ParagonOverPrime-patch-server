// Requested: 141baf460
// Entry: 141baf460
// End: 141baf481
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141baf460(void)

{
  uint uVar1;
  int iVar2;
  longlong lVar3;
  longlong lVar4;
  undefined8 *puVar5;
  longlong lVar6;
  ulonglong uVar8;
  ulonglong uVar7;
  longlong *plVar9;
  int iVar10;
  undefined1 auStack_188 [32];
  undefined1 *puStack_168;
  undefined8 uStack_160;
  undefined1 auStack_158 [256];
  undefined1 *puStack_58;
  undefined1 *puStack_50;
  int iStack_48;
  ulonglong uStack_38;
  undefined8 uStack_30;
  
  uStack_30 = 0x141baf469;
  lVar4 = FUN_141baed60();
  uStack_38 = _DAT_146061e68 ^ (ulonglong)auStack_188;
  iVar10 = 0x14;
  plVar9 = (longlong *)&UNK_144e274f0;
  do {
    lVar3 = *plVar9;
    puStack_58 = (undefined1 *)0x0;
    if (lVar3 == 0) {
      iStack_48 = 0;
      puStack_50 = (undefined1 *)0x0;
    }
    else {
      uVar7 = 0xffffffffffffffff;
      do {
        uVar8 = uVar7;
        uVar7 = uVar8 + 1;
      } while (*(char *)(lVar3 + uVar7) != '\0');
      puStack_168 = (undefined1 *)((ulonglong)puStack_168 & 0xffffffff00000000);
      FUN_140e0fd70(&puStack_168,0x7fffffff,lVar3,uVar7 & 0xffffffff);
      iStack_48 = (int)puStack_168;
      uVar1 = (int)puStack_168 + 1;
      if (uVar1 < 0x81) {
        if (puStack_58 != (undefined1 *)0x0) {
          lVar6 = 0;
LAB_141e163e9:
          puStack_58 = (undefined1 *)FUN_141cb53c0(puStack_58,lVar6,0);
        }
      }
      else if ((puStack_58 != (undefined1 *)0x0) || (uVar1 != 0)) {
        lVar6 = (longlong)(int)uVar1 * 2;
        goto LAB_141e163e9;
      }
      puStack_168 = auStack_158;
      if (puStack_58 != (undefined1 *)0x0) {
        puStack_168 = puStack_58;
      }
      puStack_50 = puStack_168;
      FUN_140e0f6c0(&puStack_168,uVar1,lVar3,(int)uVar8 + 2);
    }
    lVar3 = plVar9[1];
    FUN_141d7e0a0(&uStack_160,puStack_50,1);
    iVar2 = *(int *)(lVar4 + 0x228);
    *(int *)(lVar4 + 0x228) = iVar2 + 1;
    if (*(int *)(lVar4 + 0x22c) < iVar2 + 1) {
      FUN_140813630((longlong *)(lVar4 + 0x220),iVar2);
    }
    puVar5 = (undefined8 *)((longlong)iVar2 * 0x10 + *(longlong *)(lVar4 + 0x220));
    if (puVar5 != (undefined8 *)0x0) {
      *puVar5 = uStack_160;
      puVar5[1] = lVar3;
    }
    if (puStack_58 != (undefined1 *)0x0) {
      FUN_141ca4720();
    }
    plVar9 = plVar9 + 2;
    iVar10 = iVar10 + -1;
    if (iVar10 == 0) {
      FUN_1443f1b00(uStack_38 ^ (ulonglong)auStack_188);
      return;
    }
  } while( true );
}

