// Function: FUN_14167b040
// Entry: 14167b040
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_14167b040(longlong param_1)

{
  longlong *plVar1;
  undefined4 uVar2;
  float fVar3;
  longlong lVar4;
  longlong *plVar5;
  undefined8 uVar6;
  byte bVar7;
  undefined8 *puVar8;
  longlong lVar9;
  undefined8 **ppuVar10;
  longlong *plVar11;
  ulonglong uVar12;
  float fVar13;
  undefined1 *puVar14;
  int iVar15;
  int iVar16;
  int iVar17;
  undefined1 auStack_208 [32];
  float fStack_1e8;
  undefined8 uStack_1e0;
  longlong *plStack_1d8;
  int iStack_1d0;
  undefined4 uStack_1cc;
  undefined8 **ppuStack_1c8;
  undefined8 **ppuStack_1c0;
  longlong *plStack_1b8;
  undefined8 uStack_1b0;
  longlong *plStack_1a8;
  undefined1 auStack_1a0 [4];
  undefined1 auStack_19c [4];
  longlong lStack_198;
  undefined8 **ppuStack_190;
  undefined8 *puStack_188;
  undefined8 uStack_180;
  undefined8 uStack_168;
  undefined8 uStack_160;
  undefined8 uStack_158;
  undefined8 uStack_148;
  undefined4 uStack_140;
  longlong lStack_138;
  undefined8 uStack_130;
  undefined8 uStack_118;
  undefined8 uStack_110;
  undefined8 uStack_108;
  undefined8 uStack_f8;
  undefined4 uStack_f0;
  longlong lStack_e8;
  undefined8 uStack_e0;
  undefined1 auStack_d8 [16];
  undefined1 *puStack_c8;
  undefined4 uStack_c0;
  undefined4 uStack_bc;
  float fStack_b8;
  int iStack_b4;
  longlong lStack_a8;
  undefined4 uStack_a0;
  longlong lStack_98;
  undefined8 uStack_90;
  undefined1 auStack_88 [16];
  undefined1 *puStack_78;
  undefined4 uStack_70;
  undefined4 uStack_6c;
  float fStack_68;
  int iStack_64;
  longlong lStack_58;
  undefined4 uStack_50;
  ulonglong uStack_48;
  
  uStack_48 = _DAT_146061e68 ^ (ulonglong)auStack_208;
  lStack_198 = param_1;
  if (*(byte *)(param_1 + 0x1f8) < 100) {
    lStack_e8 = 0;
    uStack_e0 = 0;
    puStack_c8 = (undefined1 *)0x0;
    uStack_c0 = 0;
    uStack_bc = 0x80;
    fStack_b8 = -NAN;
    iStack_b4 = 0;
    lStack_a8 = 0;
    uStack_a0 = 0;
    lStack_98 = 0;
    uStack_90 = 0;
    puStack_78 = (undefined1 *)0x0;
    uStack_70 = 0;
    uStack_6c = 0x80;
    fStack_68 = -NAN;
    iStack_64 = 0;
    lStack_58 = 0;
    uStack_50 = 0;
    plStack_1b8 = (longlong *)0x0;
    iVar16 = 0;
    uStack_1b0 = 0;
    iVar17 = 0;
    plVar5 = *(longlong **)(*(longlong *)(param_1 + 0x118) + 0x238);
    plVar11 = plVar5 + *(int *)(*(longlong *)(param_1 + 0x118) + 0x240);
    plStack_1a8 = plVar11;
    if (plVar5 != plVar11) {
      do {
        lVar9 = *plVar5;
        if (lVar9 != 0) {
          lVar4 = FUN_141aef960();
          if ((((*(int *)(lVar4 + 0x38) <= *(int *)(*(longlong *)(lVar9 + 0x10) + 0x38)) &&
               (*(longlong *)
                 (*(longlong *)(*(longlong *)(lVar9 + 0x10) + 0x30) +
                 (longlong)*(int *)(lVar4 + 0x38) * 8) == lVar4 + 0x30)) &&
              (*(char *)(lVar9 + 0x45a) == '\0')) &&
             (((*(byte *)(lVar9 + 0x22a) & 4) == 0 && (1 < *(int *)(lVar9 + 0x330))))) {
            ppuStack_1c8 = &plStack_1d8;
            plStack_1d8 = (longlong *)0x0;
            iStack_1d0 = *(int *)(lVar9 + 0x330);
            lVar4 = (longlong)iStack_1d0;
            uVar6 = *(undefined8 *)(lVar9 + 0x328);
            if (iStack_1d0 == 0) {
              uStack_1cc = 0;
            }
            else {
              FUN_1408132f0(&plStack_1d8,iStack_1d0,0);
              func_0x0001443f7454(plStack_1d8,uVar6,lVar4 * 2);
            }
            fVar13 = fStack_b8;
            if (*(char *)(lVar9 + 0x459) == '\0') {
              if ((*(byte *)(lVar9 + 0x22a) & 8) == 0) {
                if (*(char *)(lVar9 + 0x5dc) == '\0') {
                  ppuStack_1c0 = (undefined8 **)0x0;
                  if (iStack_b4 == 0) {
                    fVar13 = (float)uStack_e0;
                    uVar12 = uStack_e0 & 0xffffffff;
                    iVar17 = (int)(float)uStack_e0 + 1;
                    uStack_e0 = CONCAT44(uStack_e0._4_4_,iVar17);
                    if (uStack_e0._4_4_ < iVar17) {
                      FUN_140863af0(&lStack_e8,uVar12);
                    }
                    iVar17 = FUN_140806c80(auStack_d8,1);
                    bVar7 = (byte)iVar17 & 0x1f;
                    if (iVar17 < 0) {
                      iVar17 = iVar17 + 0x1f;
                      bVar7 = bVar7 - 0x20;
                    }
                    puVar14 = auStack_d8;
                    if (puStack_c8 != (undefined1 *)0x0) {
                      puVar14 = puStack_c8;
                    }
                    *(uint *)(puVar14 + (longlong)(iVar17 >> 5) * 4) =
                         *(uint *)(puVar14 + (longlong)(iVar17 >> 5) * 4) & ~(1 << (bVar7 & 0x1f));
                  }
                  else {
                    fStack_b8 = *(float *)((longlong)(int)fStack_b8 * 0x20 + 4 + lStack_e8);
                    iStack_b4 = iStack_b4 + -1;
                    if (iStack_b4 != 0) {
                      *(undefined4 *)((longlong)(int)fStack_b8 * 0x20 + lStack_e8) = 0xffffffff;
                    }
                  }
                  plVar11 = plStack_1d8;
                  puVar14 = auStack_d8;
                  if (puStack_c8 != (undefined1 *)0x0) {
                    puVar14 = puStack_c8;
                  }
                  fVar3 = fVar13;
                  if ((int)fVar13 < 0) {
                    fVar3 = (float)((int)fVar13 + 0x1f);
                  }
                  *(uint *)(puVar14 + (longlong)((int)fVar3 >> 5) * 4) =
                       *(uint *)(puVar14 + (longlong)((int)fVar3 >> 5) * 4) |
                       1 << (SUB41(fVar13,0) & 0x1f);
                  ppuVar10 = (undefined8 **)((longlong)(int)fVar13 * 0x20 + lStack_e8);
                  if (ppuVar10 == (undefined8 **)0x0) {
                    ppuVar10 = (undefined8 **)0x0;
                  }
                  else {
                    *ppuVar10 = (undefined8 *)0x0;
                    lVar4 = (longlong)iStack_1d0;
                    *(int *)(ppuVar10 + 1) = iStack_1d0;
                    ppuStack_1c8 = ppuVar10;
                    if (iStack_1d0 == 0) {
                      *(undefined4 *)((longlong)ppuVar10 + 0xc) = 0;
                    }
                    else {
                      FUN_1408132f0(ppuVar10,iStack_1d0,0);
                      func_0x0001443f7454(*ppuVar10,plVar11,lVar4 * 2);
                    }
                    ppuVar10[2] = ppuStack_1c0;
                    *(undefined4 *)(ppuVar10 + 3) = 0xffffffff;
                  }
                  if (*(int *)(ppuVar10 + 1) == 0) {
                    iVar17 = 0;
                    puVar8 = (undefined8 *)&UNK_1444f7a80;
                  }
                  else {
                    iVar17 = *(int *)(ppuVar10 + 1) + -1;
                    puVar8 = *ppuVar10;
                  }
                  uVar2 = FUN_140805110(iVar17,puVar8);
                  uStack_1e0 = 0;
                  fStack_1e8 = fVar13;
                  FUN_140e63540(&lStack_e8,auStack_1a0,uVar2,ppuVar10);
                }
                else {
                  uVar6 = func_0x00014178f2a0(lVar9,&ppuStack_190);
                  FUN_14165a020(&lStack_e8,&plStack_1d8,uVar6);
                }
                uVar2 = func_0x0001417ac4e0(lVar9);
                fVar13 = fStack_68;
                if (iStack_64 == 0) {
                  fVar13 = (float)uStack_90;
                  uVar12 = uStack_90 & 0xffffffff;
                  iVar17 = (int)(float)uStack_90 + 1;
                  uStack_90 = CONCAT44(uStack_90._4_4_,iVar17);
                  if (uStack_90._4_4_ < iVar17) {
                    FUN_140863af0(&lStack_98,uVar12);
                  }
                  iVar17 = FUN_140806c80(auStack_88,1);
                  bVar7 = (byte)iVar17 & 0x1f;
                  if (iVar17 < 0) {
                    iVar17 = iVar17 + 0x1f;
                    bVar7 = bVar7 - 0x20;
                  }
                  puVar14 = auStack_88;
                  if (puStack_78 != (undefined1 *)0x0) {
                    puVar14 = puStack_78;
                  }
                  *(uint *)(puVar14 + (longlong)(iVar17 >> 5) * 4) =
                       *(uint *)(puVar14 + (longlong)(iVar17 >> 5) * 4) & ~(1 << (bVar7 & 0x1f));
                }
                else {
                  fStack_68 = *(float *)((longlong)(int)fStack_68 * 0x20 + 4 + lStack_98);
                  iStack_64 = iStack_64 + -1;
                  if (iStack_64 != 0) {
                    *(undefined4 *)((longlong)(int)fStack_68 * 0x20 + lStack_98) = 0xffffffff;
                  }
                }
                plVar11 = plStack_1d8;
                puVar14 = auStack_88;
                if (puStack_78 != (undefined1 *)0x0) {
                  puVar14 = puStack_78;
                }
                fVar3 = fVar13;
                if ((int)fVar13 < 0) {
                  fVar3 = (float)((int)fVar13 + 0x1f);
                }
                *(uint *)(puVar14 + (longlong)((int)fVar3 >> 5) * 4) =
                     *(uint *)(puVar14 + (longlong)((int)fVar3 >> 5) * 4) |
                     1 << (SUB41(fVar13,0) & 0x1f);
                ppuVar10 = (undefined8 **)((longlong)(int)fVar13 * 0x20 + lStack_98);
                if (ppuVar10 == (undefined8 **)0x0) {
                  ppuVar10 = (undefined8 **)0x0;
                }
                else {
                  *ppuVar10 = (undefined8 *)0x0;
                  lVar9 = (longlong)iStack_1d0;
                  *(int *)(ppuVar10 + 1) = iStack_1d0;
                  ppuStack_1c8 = ppuVar10;
                  if (iStack_1d0 == 0) {
                    *(undefined4 *)((longlong)ppuVar10 + 0xc) = 0;
                  }
                  else {
                    FUN_1408132f0(ppuVar10,iStack_1d0,0);
                    func_0x0001443f7454(*ppuVar10,plVar11,lVar9 * 2);
                  }
                  *(undefined4 *)(ppuVar10 + 2) = uVar2;
                  *(undefined4 *)(ppuVar10 + 3) = 0xffffffff;
                }
                if (*(int *)(ppuVar10 + 1) == 0) {
                  iVar17 = 0;
                  puVar8 = (undefined8 *)&UNK_1444f7a80;
                }
                else {
                  iVar17 = *(int *)(ppuVar10 + 1) + -1;
                  puVar8 = *ppuVar10;
                }
                uVar2 = FUN_140805110(iVar17,puVar8);
                uStack_1e0 = 0;
                fStack_1e8 = fVar13;
                FUN_140e63540(&lStack_98,auStack_19c,uVar2,ppuVar10);
                plVar11 = plStack_1a8;
              }
            }
            else {
              lVar9 = (longlong)iVar16;
              iVar15 = iVar16 + 1;
              uStack_1b0 = CONCAT44(uStack_1b0._4_4_,iVar15);
              if (iVar17 < iVar15) {
                FUN_140813630(&plStack_1b8,iVar16);
                iVar15 = (int)uStack_1b0;
              }
              iVar16 = iVar15;
              plVar1 = plStack_1d8;
              ppuVar10 = (undefined8 **)(plStack_1b8 + lVar9 * 2);
              *ppuVar10 = (undefined8 *)0x0;
              lVar9 = (longlong)iStack_1d0;
              *(int *)(ppuVar10 + 1) = iStack_1d0;
              ppuStack_1c8 = ppuVar10;
              if (iStack_1d0 == 0) {
                *(undefined4 *)((longlong)ppuVar10 + 0xc) = 0;
              }
              else {
                FUN_1408132f0(ppuVar10,iStack_1d0,0);
                func_0x0001443f7454(*ppuVar10,plVar1,lVar9 * 2);
              }
            }
            if (plStack_1d8 != (longlong *)0x0) {
              FUN_141ca4720();
            }
            iVar17 = uStack_1b0._4_4_;
          }
        }
        plVar5 = plVar5 + 1;
      } while (plVar5 != plVar11);
    }
    plVar5 = plStack_1b8;
    ppuStack_190 = &plStack_1d8;
    ppuStack_1c8 = &puStack_188;
    plStack_1a8 = &lStack_138;
    plStack_1d8 = (longlong *)0x0;
    iStack_1d0 = iVar16;
    if (iVar16 == 0) {
      uStack_1cc = 0;
    }
    else {
      FUN_140813260(&plStack_1d8,iVar16,0);
      plVar11 = plStack_1d8;
      iVar17 = iVar16;
      do {
        *plVar11 = 0;
        iVar15 = (int)plVar5[1];
        lVar9 = *plVar5;
        *(int *)(plVar11 + 1) = iVar15;
        if (iVar15 == 0) {
          *(undefined4 *)((longlong)plVar11 + 0xc) = 0;
        }
        else {
          ppuStack_1c0 = (undefined8 **)plVar11;
          FUN_1408132f0(plVar11,iVar15,0);
          func_0x0001443f7454(*plVar11,lVar9);
        }
        plVar11 = plVar11 + 2;
        plVar5 = plVar5 + 2;
        iVar17 = iVar17 + -1;
      } while (iVar17 != 0);
    }
    ppuStack_1c0 = &puStack_188;
    puStack_188 = (undefined8 *)0x0;
    uStack_180 = 0;
    uStack_168 = 0;
    uStack_160 = 0x8000000000;
    uStack_158 = 0xffffffff;
    uStack_148 = 0;
    uStack_140 = 0;
    FUN_14165e9b0(&puStack_188,&lStack_98);
    ppuStack_1c0 = (undefined8 **)&lStack_138;
    lStack_138 = 0;
    uStack_130 = 0;
    uStack_118 = 0;
    uStack_110 = 0x8000000000;
    uStack_108 = 0xffffffff;
    uStack_f8 = 0;
    uStack_f0 = 0;
    FUN_14165ea40(&lStack_138,&lStack_e8);
    plVar5 = (longlong *)FUN_141d52820(&ppuStack_1c0);
    lVar9 = *plVar5;
    lVar4 = *(longlong *)(lStack_198 + 0x170);
    uVar6 = FUN_1414a1d80();
    fStack_1e8 = (float)((double)(lVar9 - lVar4) * 1e-07);
    FUN_1414bea60(uVar6,&lStack_138,&puStack_188,&plStack_1d8);
    plVar11 = plStack_1b8;
    plVar5 = plStack_1b8;
    for (; iVar16 != 0; iVar16 = iVar16 + -1) {
      if (*plVar5 != 0) {
        FUN_141ca4720();
      }
      plVar5 = plVar5 + 2;
    }
    if (plVar11 != (longlong *)0x0) {
      FUN_141ca4720(plVar11);
    }
    uStack_50 = 0;
    if (lStack_58 != 0) {
      FUN_141ca4720();
    }
    FUN_14149a9a0(&lStack_98,0);
    if (puStack_78 != (undefined1 *)0x0) {
      FUN_141ca4720();
    }
    if (lStack_98 != 0) {
      FUN_141ca4720();
    }
    uStack_a0 = 0;
    if (lStack_a8 != 0) {
      FUN_141ca4720();
    }
    FUN_14149a9a0(&lStack_e8,0);
    if (puStack_c8 != (undefined1 *)0x0) {
      FUN_141ca4720();
    }
    if (lStack_e8 != 0) {
      FUN_141ca4720();
    }
  }
  FUN_1443f1b00(uStack_48 ^ (ulonglong)auStack_208);
  return;
}


