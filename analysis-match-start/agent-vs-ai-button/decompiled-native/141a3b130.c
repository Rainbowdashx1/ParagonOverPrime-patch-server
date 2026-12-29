// Entry: 141a3b130
// Requested addresses: 141a3b130
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141a3b130(longlong *param_1,byte param_2,undefined1 param_3)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  char cVar4;
  byte bVar5;
  char cVar6;
  byte bVar7;
  uint uVar8;
  undefined4 uVar9;
  undefined8 uVar10;
  longlong lVar11;
  undefined **ppuVar12;
  uint uVar13;
  byte bVar14;
  undefined1 auStack_158 [32];
  undefined1 uStack_138;
  undefined4 uStack_130;
  byte abStack_128 [8];
  undefined1 auStack_120 [8];
  undefined8 uStack_118;
  undefined8 uStack_110;
  undefined1 auStack_108 [8];
  longlong *plStack_100;
  undefined8 *puStack_e8;
  int iStack_e0;
  undefined1 auStack_d8 [8];
  undefined8 uStack_d0;
  undefined *puStack_c8;
  undefined **ppuStack_b8;
  undefined *puStack_a8;
  undefined8 uStack_a0;
  undefined4 uStack_98;
  undefined4 uStack_94;
  undefined4 uStack_90;
  undefined4 uStack_8c;
  undefined *puStack_88;
  undefined **ppuStack_78;
  undefined *puStack_68;
  undefined8 uStack_60;
  undefined4 uStack_58;
  undefined4 uStack_54;
  undefined4 uStack_50;
  undefined4 uStack_4c;
  ulonglong uStack_48;
  
  uStack_48 = _DAT_146061e68 ^ (ulonglong)auStack_158;
  abStack_128[1] = 0;
  abStack_128[0] = param_2;
  FUN_141a06350(param_1,abStack_128,abStack_128 + 1);
  FUN_141c89bc0(auStack_108);
  uVar10 = func_0x0001414e1470(param_1);
  cVar4 = FUN_1414d42e0(uVar10,auStack_108);
  if (cVar4 == '\0') {
    FUN_141a664c0();
    uVar10 = func_0x00014153d070(param_1);
    FUN_14152edc0(uVar10);
    uVar10 = func_0x0001414e1470(param_1);
    FUN_1414d42e0(uVar10,auStack_108);
    param_3 = 0;
  }
  else {
    lVar11 = FUN_1414df2a0(param_1);
    bVar7 = abStack_128[0];
    if (*(char *)(lVar11 + 0x4e) == '\0') {
      if (abStack_128[0] != 0) {
        uVar10 = FUN_1414e04a0(param_1);
        cVar4 = FUN_1414ee2e0(uVar10);
        if (((cVar4 == '\0') &&
            (lVar11 = func_0x000141445db0(param_1), *(char *)(lVar11 + 0x1f1) == '\0')) &&
           (*(char *)((longlong)param_1 + 0x349) == '\0')) {
          FUN_141b82270(param_1,1);
          if (param_1[0x60] != 0) {
            iVar3 = *(int *)(param_1[0x60] + 0xc);
            if (iVar3 < _DAT_1461958d4) {
              uVar13 = iVar3 >> 0x1f & 0xffff;
              uVar8 = iVar3 + uVar13;
              lVar11 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar8 >> 0x10) * 8) +
                       (longlong)(int)((uVar8 & 0xffff) - uVar13) * 0x18;
            }
            else {
              lVar11 = 0;
            }
            if ((*(uint *)(lVar11 + 8) >> 0x1d & 1) == 0) {
              lVar11 = FUN_1419f9b10(param_1);
              if (lVar11 != 0) {
                bVar14 = bVar7;
                if (1 < (byte)(*(char *)(lVar11 + 0x301) - 0xcU)) {
                  bVar14 = (char)param_1[0x6d] == '\0' & bVar7;
                }
                uVar9 = 1;
                if (bVar14 != 0) {
                  uVar9 = 4;
                }
                (**(code **)(*(longlong *)param_1[0x60] + 0x280))((longlong *)param_1[0x60],uVar9);
              }
              lVar11 = FUN_1414df2a0(param_1);
              if ((*(char *)(lVar11 + 0x4b) == '\x0f') &&
                 (lVar11 = func_0x0001414e1470(param_1), *(longlong *)(lVar11 + 0x28) != -1)) {
                bVar14 = FUN_141a05c30(param_1,abStack_128);
                lVar11 = func_0x0001414e1470(param_1);
                bVar5 = func_0x0001414ed100(lVar11 + 0x28);
                if ((bVar5 & bVar14) == 0) {
                  uVar10 = func_0x0001414e1470(param_1);
                  cVar4 = FUN_1414ee360(uVar10);
                  if (cVar4 != '\0') {
                    FUN_1415afe00(param_1[0x58],3);
                    FUN_141b14180(param_1[0x58],1);
                    *(undefined1 *)(param_1[0x58] + 0x301) = 0;
                    goto LAB_141a3b576;
                  }
                }
              }
              lVar11 = FUN_1419f9b10(param_1);
              if (lVar11 != 0) {
                cVar4 = *(char *)(lVar11 + 0x301);
                lVar11 = func_0x0001414e1470(param_1);
                if (*(longlong *)(lVar11 + 0x28) != -1) {
                  uVar10 = func_0x0001414e1470(param_1);
                  cVar6 = FUN_1414ee360(uVar10);
                  if (cVar4 == '\x02') {
                    lVar11 = FUN_1414df2a0(param_1);
                    cVar4 = *(char *)(lVar11 + 0x4b);
                    if (cVar6 != '\0') {
                      lVar11 = func_0x0001414e1470(param_1);
                      bVar7 = func_0x0001414ed100(lVar11 + 0x28);
                      if (cVar4 == '\x0f') {
                        bVar14 = FUN_141a05c30(param_1,auStack_120);
                        bVar7 = bVar7 & bVar14;
                      }
                    }
                  }
                }
              }
              if (bVar7 != 0) {
                uStack_110 = 0;
                FUN_141f88ac0(&uStack_118,param_1[0x58]);
                ppuStack_78 = (undefined **)0x0;
                uStack_60 = uStack_118;
                puStack_68 = &UNK_144bebf88;
                puStack_88 = &UNK_141a04fe0;
                lVar11 = (**(code **)(*param_1 + 0x160))(param_1);
                if (*(longlong *)(lVar11 + 0x180) == 0) {
                  uVar10 = *(undefined8 *)(lVar11 + 0x368);
                }
                else {
                  uVar10 = *(undefined8 *)(*(longlong *)(lVar11 + 0x180) + 0xd0);
                }
                puStack_e8 = (undefined8 *)0x0;
                iStack_e0 = 0;
                FUN_141f88ac0(auStack_d8,0);
                uStack_d0 = 0;
                puStack_c8 = puStack_88;
                ppuStack_b8 = ppuStack_78;
                ppuStack_78 = (undefined **)0x0;
                puStack_a8 = puStack_68;
                uStack_a0 = uStack_60;
                uStack_98 = uStack_58;
                uStack_94 = uStack_54;
                uStack_90 = uStack_50;
                uStack_8c = uStack_4c;
                puStack_88 = (undefined *)0x0;
                uStack_130 = 0xbf800000;
                uStack_138 = 0;
                FUN_1439f21d0(uVar10,&uStack_110,&puStack_e8,0x3e4ccccd);
                if (puStack_c8 != (undefined *)0x0) {
                  ppuVar12 = &puStack_a8;
                  if (ppuStack_b8 != (undefined **)0x0) {
                    ppuVar12 = ppuStack_b8;
                  }
                  (**(code **)(*ppuVar12 + 0x10))();
                }
                if ((iStack_e0 != 0) && (puStack_e8 != (undefined8 *)0x0)) {
                  (**(code **)*puStack_e8)(puStack_e8,0);
                  if (puStack_e8 != (undefined8 *)0x0) {
                    puStack_e8 = (undefined8 *)FUN_141cb53c0(puStack_e8,0,0);
                  }
                  iStack_e0 = 0;
                }
                if ((iStack_e0 != 0) && (puStack_e8 != (undefined8 *)0x0)) {
                  (**(code **)*puStack_e8)(puStack_e8,0);
                  if (puStack_e8 != (undefined8 *)0x0) {
                    puStack_e8 = (undefined8 *)FUN_141cb53c0(puStack_e8,0,0);
                  }
                  iStack_e0 = 0;
                }
                if (puStack_e8 != (undefined8 *)0x0) {
                  FUN_141ca4720();
                }
                if (puStack_88 != (undefined *)0x0) {
                  ppuVar12 = &puStack_68;
                  if (ppuStack_78 != (undefined **)0x0) {
                    ppuVar12 = ppuStack_78;
                  }
                  (**(code **)(*ppuVar12 + 0x10))();
                }
              }
            }
          }
        }
        goto LAB_141a3b576;
      }
    }
    else {
      param_3 = 0;
    }
  }
  FUN_141b82270(param_1,0,param_3);
LAB_141a3b576:
  if (plStack_100 != (longlong *)0x0) {
    LOCK();
    plVar1 = plStack_100 + 1;
    lVar11 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar11 == 1) {
      (**(code **)*plStack_100)(plStack_100);
      LOCK();
      piVar2 = (int *)((longlong)plStack_100 + 0xc);
      iVar3 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plStack_100 + 8))(plStack_100,1);
      }
    }
  }
  FUN_1443f1b00(uStack_48 ^ (ulonglong)auStack_158);
  return;
}


