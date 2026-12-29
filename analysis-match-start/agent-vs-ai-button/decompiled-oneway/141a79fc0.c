// Entry: 141a79fc0
// Requested addresses: 141a79fc0
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141a79fc0(longlong *param_1,longlong param_2)

{
  int *piVar1;
  short sVar2;
  short sVar3;
  double dVar4;
  longlong *plVar5;
  char cVar6;
  int iVar7;
  int iVar8;
  int iVar9;
  longlong lVar10;
  undefined8 uVar11;
  undefined8 *puVar12;
  longlong *plVar13;
  short *psVar14;
  longlong lVar15;
  undefined *puVar16;
  undefined **ppuVar17;
  longlong *plVar18;
  longlong lVar19;
  bool bVar20;
  undefined1 auStack_1a8 [32];
  ushort uStack_188;
  undefined4 uStack_180;
  longlong lStack_178;
  undefined8 uStack_170;
  undefined *puStack_168;
  undefined8 uStack_160;
  longlong lStack_158;
  short *psStack_150;
  undefined8 uStack_148;
  longlong *plStack_140;
  undefined8 uStack_138;
  undefined *puStack_130;
  undefined8 uStack_128;
  undefined *puStack_120;
  undefined8 uStack_118;
  longlong *plStack_110;
  int iStack_108;
  undefined1 auStack_100 [8];
  longlong *plStack_f8;
  undefined8 *puStack_e8;
  int iStack_e0;
  undefined1 auStack_d8 [8];
  undefined8 uStack_d0;
  code *pcStack_c8;
  undefined **ppuStack_b8;
  undefined *puStack_a8;
  longlong *plStack_a0;
  undefined4 uStack_98;
  undefined4 uStack_94;
  undefined4 uStack_90;
  undefined4 uStack_8c;
  code *pcStack_88;
  undefined **ppuStack_78;
  undefined *puStack_68;
  longlong *plStack_60;
  undefined4 uStack_58;
  undefined4 uStack_54;
  undefined4 uStack_50;
  undefined4 uStack_4c;
  ulonglong uStack_48;
  
  uStack_48 = _DAT_146061e68 ^ (ulonglong)auStack_1a8;
  lStack_158 = param_2;
  FUN_141a5a280(param_2,&plStack_110);
  plVar18 = (longlong *)&DAT_1444f7a80;
  plVar13 = (longlong *)&DAT_1444f7a80;
  if (iStack_108 != 0) {
    plVar13 = plStack_110;
  }
  iVar7 = FUN_141c73af0(plVar13,&UNK_144bed568);
  if (iVar7 != 0) {
    plVar13 = (longlong *)&DAT_1444f7a80;
    if (iStack_108 != 0) {
      plVar13 = plStack_110;
    }
    iVar7 = FUN_141c73af0(plVar13,&UNK_144bed570);
    if (iVar7 == 0) {
      plStack_140 = (longlong *)0x0;
      uStack_138 = 0;
      FUN_140813ba0(&plStack_140,10);
      iVar7 = (int)uStack_138 + 10;
      uStack_138 = CONCAT44(uStack_138._4_4_,iVar7);
      if (uStack_138._4_4_ < iVar7) {
        FUN_1408136b0(&plStack_140);
        iVar7 = (int)uStack_138;
      }
      plVar5 = plStack_140;
      uStack_188 = 0x3f;
      FUN_1408b88b0(plStack_140,10,&UNK_144bed580);
      plVar13 = *(longlong **)(param_2 + 0x28);
      if ((int)plVar13[1] != *(int *)((longlong)plVar13 + 0x34)) {
        if (iVar7 == 0) {
          iVar8 = 0;
        }
        else {
          iVar8 = iVar7 + -1;
          plVar18 = plVar5;
        }
        iVar8 = FUN_140805110(iVar8,plVar18);
        plVar18 = plVar13 + 7;
        if ((longlong *)plVar13[8] != (longlong *)0x0) {
          plVar18 = (longlong *)plVar13[8];
        }
        iVar8 = *(int *)((longlong)plVar18 + ((longlong)(int)plVar13[9] - 1U & (longlong)iVar8) * 4)
        ;
        if (iVar8 != -1) {
          lVar10 = *plVar13;
          do {
            lVar19 = (longlong)iVar8;
            iVar9 = *(int *)(lVar10 + 8 + lVar19 * 0x28);
            if (iVar9 == iVar7) {
              if (1 < iVar9) {
                iVar9 = func_0x000141c73aa0(*(undefined8 *)(lVar10 + lVar19 * 0x28),plStack_140);
                bVar20 = iVar9 == 0;
                goto LAB_141a7a1c2;
              }
LAB_141a7a385:
              if ((((iVar8 != -1) && (lVar10 = *plVar13 + lVar19 * 0x28, lVar10 != 0)) &&
                  (plVar13 = (longlong *)(lVar10 + 0x10), plVar13 != (longlong *)0x0)) &&
                 (*plVar13 != 0)) {
                bVar20 = true;
                goto LAB_141a7a1dc;
              }
              break;
            }
            bVar20 = iVar7 + iVar9 == 1;
LAB_141a7a1c2:
            if (bVar20) goto LAB_141a7a385;
            lVar10 = *plVar13;
            iVar8 = *(int *)(lVar10 + 0x20 + lVar19 * 0x28);
          } while (iVar8 != -1);
        }
      }
      bVar20 = false;
LAB_141a7a1dc:
      if (plStack_140 != (longlong *)0x0) {
        FUN_141ca4720(plStack_140);
      }
      if (bVar20) {
        uVar11 = FUN_1414e04a0(param_1);
        FUN_1414f75c0(uVar11);
        puStack_168 = (undefined *)0x0;
        uStack_160 = 0;
        FUN_140813ba0(&puStack_168,10);
        iVar7 = (int)uStack_160 + 10;
        uStack_160 = CONCAT44(uStack_160._4_4_,iVar7);
        if (uStack_160._4_4_ < iVar7) {
          FUN_1408136b0(&puStack_168);
        }
        uStack_188 = 0x3f;
        FUN_1408b88b0(puStack_168,10,&UNK_144bed580);
        puVar12 = (undefined8 *)FUN_141d9d230(*(undefined8 *)(lStack_158 + 0x28),&puStack_168);
        puVar16 = (undefined *)*puVar12;
        plVar13 = (longlong *)puVar12[1];
        if (plVar13 != (longlong *)0x0) {
          *(int *)(plVar13 + 1) = (int)plVar13[1] + 1;
        }
        puStack_130 = puVar16;
        uStack_128 = plVar13;
        if (puStack_168 != (undefined *)0x0) {
          FUN_141ca4720();
        }
        puStack_168 = (undefined *)0x0;
        uStack_160 = 0;
        FUN_140813ba0(&puStack_168,7);
        iVar7 = (int)uStack_160 + 7;
        uStack_160 = CONCAT44(uStack_160._4_4_,iVar7);
        if (uStack_160._4_4_ < iVar7) {
          FUN_1408136b0(&puStack_168);
        }
        uStack_188 = 0x3f;
        FUN_1408b88b0(puStack_168,7,&UNK_144b77b50);
        FUN_141d9d380(puVar16,&psStack_150,&puStack_168);
        if (puStack_168 != (undefined *)0x0) {
          FUN_141ca4720();
        }
        lStack_178 = 0;
        uStack_170 = 0;
        FUN_140813ba0(&lStack_178,0x11);
        iVar7 = (int)uStack_170 + 0x11;
        uStack_170 = CONCAT44(uStack_170._4_4_,iVar7);
        if (uStack_170._4_4_ < iVar7) {
          FUN_1408136b0(&lStack_178);
          iVar7 = (int)uStack_170;
        }
        lVar10 = lStack_178;
        uStack_188 = 0x3f;
        FUN_1408b88b0(lStack_178,0x11,&UNK_144bed590);
        if ((int)uStack_148 == iVar7) {
          if ((int)uStack_148 < 2) {
            bVar20 = true;
          }
          else {
            psVar14 = psStack_150;
            do {
              sVar2 = *psVar14;
              sVar3 = *(short *)((longlong)psVar14 + (lVar10 - (longlong)psStack_150));
              if (sVar2 != sVar3) break;
              psVar14 = psVar14 + 1;
            } while (sVar3 != 0);
            bVar20 = sVar2 == sVar3;
          }
        }
        else {
          bVar20 = (int)uStack_148 + iVar7 == 1;
        }
        if (lVar10 != 0) {
          FUN_141ca4720(lVar10);
        }
        if (bVar20) {
          *(undefined1 *)(param_1 + 0x803a) = 1;
        }
        else {
          lStack_178 = 0;
          uStack_170 = 0;
          FUN_140813ba0(&lStack_178,0xc);
          iVar7 = (int)uStack_170 + 0xc;
          uStack_170 = CONCAT44(uStack_170._4_4_,iVar7);
          if (uStack_170._4_4_ < iVar7) {
            FUN_1408136b0(&lStack_178);
            iVar7 = (int)uStack_170;
          }
          lVar10 = lStack_178;
          uStack_188 = 0x3f;
          FUN_1408b88b0(lStack_178,0xc,&UNK_144bed5a8);
          if ((int)uStack_148 == iVar7) {
            if ((int)uStack_148 < 2) {
              bVar20 = true;
            }
            else {
              psVar14 = psStack_150;
              do {
                sVar2 = *psVar14;
                sVar3 = *(short *)((longlong)psVar14 + (lVar10 - (longlong)psStack_150));
                if (sVar2 != sVar3) break;
                psVar14 = psVar14 + 1;
              } while (sVar3 != 0);
              bVar20 = sVar2 == sVar3;
            }
          }
          else {
            bVar20 = (int)uStack_148 + iVar7 == 1;
          }
          if (lVar10 != 0) {
            FUN_141ca4720(lVar10);
          }
          if (bVar20) {
            uVar11 = FUN_141a0b300(param_1);
            FUN_141a3da30(uVar11,0);
            FUN_141a79660(param_1);
            lStack_158 = 0;
            ppuStack_78 = (undefined **)0x0;
            puStack_68 = &UNK_144501cc0;
            pcStack_88 = FUN_141a47040;
            plStack_60 = param_1;
            lVar10 = (**(code **)(*param_1 + 0x160))(param_1);
            if (*(longlong *)(lVar10 + 0x180) == 0) {
              uVar11 = *(undefined8 *)(lVar10 + 0x368);
            }
            else {
              uVar11 = *(undefined8 *)(*(longlong *)(lVar10 + 0x180) + 0xd0);
            }
            puStack_e8 = (undefined8 *)0x0;
            iStack_e0 = 0;
            FUN_141f88ac0(auStack_d8,0);
            uStack_d0 = 0;
            pcStack_c8 = pcStack_88;
            ppuStack_b8 = ppuStack_78;
            ppuStack_78 = (undefined **)0x0;
            puStack_a8 = puStack_68;
            plStack_a0 = plStack_60;
            uStack_98 = uStack_58;
            uStack_94 = uStack_54;
            uStack_90 = uStack_50;
            uStack_8c = uStack_4c;
            pcStack_88 = (code *)0x0;
            uStack_180 = 0xbf800000;
            uStack_188 = uStack_188 & 0xff00;
            FUN_1439f21d0(uVar11,&lStack_158,&puStack_e8,0x3f000000);
            if (pcStack_c8 != (code *)0x0) {
              ppuVar17 = &puStack_a8;
              if (ppuStack_b8 != (undefined **)0x0) {
                ppuVar17 = ppuStack_b8;
              }
              (**(code **)(*ppuVar17 + 0x10))();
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
            if (pcStack_88 != (code *)0x0) {
              ppuVar17 = &puStack_68;
              if (ppuStack_78 != (undefined **)0x0) {
                ppuVar17 = ppuStack_78;
              }
              (**(code **)(*ppuVar17 + 0x10))();
            }
          }
        }
        if (psStack_150 != (short *)0x0) {
          FUN_141ca4720();
        }
        if (plVar13 != (longlong *)0x0) {
          plVar18 = plVar13 + 1;
          *(int *)plVar18 = (int)*plVar18 + -1;
          if ((int)*plVar18 == 0) {
            (**(code **)*plVar13)(plVar13);
            piVar1 = (int *)((longlong)plVar13 + 0xc);
            *piVar1 = *piVar1 + -1;
            if (*piVar1 == 0) {
              (**(code **)(*plVar13 + 8))(plVar13,1);
            }
          }
        }
      }
    }
    else {
      plVar13 = (longlong *)&DAT_1444f7a80;
      if (iStack_108 != 0) {
        plVar13 = plStack_110;
      }
      iVar7 = FUN_141c73af0(plVar13,&UNK_144bed5b4);
      if (iVar7 == 0) {
        puStack_120 = (undefined *)0x0;
        uStack_118 = 0;
        FUN_140813ba0(&puStack_120,0xb);
        iVar7 = (int)uStack_118 + 0xb;
        uStack_118 = CONCAT44(uStack_118._4_4_,iVar7);
        if (uStack_118._4_4_ < iVar7) {
          FUN_1408136b0(&puStack_120);
          iVar7 = (int)uStack_118;
        }
        puVar16 = puStack_120;
        uStack_188 = 0x3f;
        FUN_1408b88b0(puStack_120,0xb,&UNK_144b7d738);
        plVar13 = *(longlong **)(param_2 + 0x28);
        if ((int)plVar13[1] != *(int *)((longlong)plVar13 + 0x34)) {
          if (iVar7 == 0) {
            puVar16 = &DAT_1444f7a80;
            iVar8 = 0;
          }
          else {
            iVar8 = iVar7 + -1;
          }
          iVar8 = FUN_140805110(iVar8,puVar16);
          plVar18 = plVar13 + 7;
          if ((longlong *)plVar13[8] != (longlong *)0x0) {
            plVar18 = (longlong *)plVar13[8];
          }
          iVar8 = *(int *)((longlong)plVar18 +
                          ((longlong)(int)plVar13[9] - 1U & (longlong)iVar8) * 4);
          if (iVar8 != -1) {
            lVar10 = *plVar13;
            do {
              lVar19 = (longlong)iVar8;
              iVar9 = *(int *)(lVar10 + 8 + lVar19 * 0x28);
              if (iVar9 == iVar7) {
                if (1 < iVar9) {
                  iVar9 = func_0x000141c73aa0(*(undefined8 *)(lVar10 + lVar19 * 0x28),puStack_120);
                  bVar20 = iVar9 == 0;
                  goto LAB_141a7a78d;
                }
LAB_141a7a7fb:
                if ((((iVar8 != -1) && (lVar10 = *plVar13 + lVar19 * 0x28, lVar10 != 0)) &&
                    (plVar13 = (longlong *)(lVar10 + 0x10), plVar13 != (longlong *)0x0)) &&
                   (*plVar13 != 0)) {
                  bVar20 = true;
                  goto LAB_141a7a7a3;
                }
                break;
              }
              bVar20 = iVar9 + iVar7 == 1;
LAB_141a7a78d:
              if (bVar20) goto LAB_141a7a7fb;
              lVar10 = *plVar13;
              iVar8 = *(int *)(lVar10 + 0x20 + lVar19 * 0x28);
            } while (iVar8 != -1);
          }
        }
        bVar20 = false;
LAB_141a7a7a3:
        if (puStack_120 != (undefined *)0x0) {
          FUN_141ca4720(puStack_120);
        }
        if ((bVar20) && (lVar10 = FUN_141a18de0(param_1), lVar10 != 0)) {
          lVar15 = FUN_141ada9b0();
          lVar19 = lStack_158;
          if ((*(int *)(lVar15 + 0x38) <= *(int *)(*(longlong *)(lVar10 + 0x10) + 0x38)) &&
             (*(longlong *)
               (*(longlong *)(*(longlong *)(lVar10 + 0x10) + 0x30) +
               (longlong)*(int *)(lVar15 + 0x38) * 8) == lVar15 + 0x30)) {
            FUN_141a271e0(lVar10,lStack_158);
          }
        }
        else {
          lVar19 = lStack_158;
        }
        puStack_130 = (undefined *)0x0;
        uStack_128 = (longlong *)0x0;
        FUN_140813ba0(&puStack_130,0x12);
        iVar7 = (int)uStack_128 + 0x12;
        uStack_128 = (longlong *)CONCAT44(uStack_128._4_4_,iVar7);
        if (uStack_128._4_4_ < iVar7) {
          FUN_1408136b0(&puStack_130);
          iVar7 = (int)uStack_128;
        }
        puVar16 = puStack_130;
        uStack_188 = 0x3f;
        FUN_1408b88b0(puStack_130,0x12,&UNK_144bed5c0);
        plVar13 = *(longlong **)(lVar19 + 0x28);
        if ((int)plVar13[1] != *(int *)((longlong)plVar13 + 0x34)) {
          if (iVar7 == 0) {
            puVar16 = &DAT_1444f7a80;
            iVar8 = 0;
          }
          else {
            iVar8 = iVar7 + -1;
          }
          iVar8 = FUN_140805110(iVar8,puVar16);
          plVar18 = plVar13 + 7;
          if ((longlong *)plVar13[8] != (longlong *)0x0) {
            plVar18 = (longlong *)plVar13[8];
          }
          iVar8 = *(int *)((longlong)plVar18 +
                          ((longlong)(int)plVar13[9] - 1U & (longlong)iVar8) * 4);
          if (iVar8 != -1) {
            lVar10 = *plVar13;
            do {
              lVar19 = (longlong)iVar8;
              iVar9 = *(int *)(lVar10 + 8 + lVar19 * 0x28);
              if (iVar9 == iVar7) {
                if (1 < iVar9) {
                  iVar9 = func_0x000141c73aa0(*(undefined8 *)(lVar10 + lVar19 * 0x28),puStack_130);
                  bVar20 = iVar9 == 0;
                  goto LAB_141a7a912;
                }
LAB_141a7a9ea:
                if ((((iVar8 != -1) && (lVar10 = *plVar13 + lVar19 * 0x28, lVar10 != 0)) &&
                    (plVar13 = (longlong *)(lVar10 + 0x10), plVar13 != (longlong *)0x0)) &&
                   (*plVar13 != 0)) {
                  bVar20 = true;
                  goto LAB_141a7a92c;
                }
                break;
              }
              bVar20 = iVar7 + iVar9 == 1;
LAB_141a7a912:
              if (bVar20) goto LAB_141a7a9ea;
              lVar10 = *plVar13;
              iVar8 = *(int *)(lVar10 + 0x20 + lVar19 * 0x28);
            } while (iVar8 != -1);
          }
        }
        bVar20 = false;
LAB_141a7a92c:
        if (puStack_130 != (undefined *)0x0) {
          FUN_141ca4720(puStack_130);
        }
        if (bVar20) {
          psStack_150 = (short *)0x0;
          uStack_148 = 0;
          FUN_140813ba0(&psStack_150,0x12);
          iVar7 = (int)uStack_148 + 0x12;
          uStack_148 = CONCAT44(uStack_148._4_4_,iVar7);
          if (uStack_148._4_4_ < iVar7) {
            FUN_1408136b0(&psStack_150);
          }
          uStack_188 = 0x3f;
          FUN_1408b88b0(psStack_150,0x12,&UNK_144bed5c0);
          lVar10 = lStack_158;
          cVar6 = FUN_141d9d170(*(undefined8 *)(lStack_158 + 0x28),&psStack_150);
          if (psStack_150 != (short *)0x0) {
            FUN_141ca4720();
          }
          if (cVar6 != '\0') {
            *(undefined1 *)((longlong)param_1 + 0x40092) = 1;
            lVar10 = FUN_1414e1050(param_1);
            FUN_1408076f0(lVar10 + 0x78);
            goto LAB_141a7b13c;
          }
          *(undefined1 *)((longlong)param_1 + 0x40092) = 0;
        }
        else {
          lVar10 = lStack_158;
        }
        puStack_168 = (undefined *)0x0;
        uStack_160 = 0;
        FUN_140813ba0(&puStack_168,0xd);
        iVar7 = (int)uStack_160 + 0xd;
        uStack_160 = CONCAT44(uStack_160._4_4_,iVar7);
        if (uStack_160._4_4_ < iVar7) {
          FUN_1408136b0(&puStack_168);
          iVar7 = (int)uStack_160;
        }
        puVar16 = puStack_168;
        uStack_188 = 0x3f;
        FUN_1408b88b0(puStack_168,0xd,&UNK_144bed5d8);
        plVar13 = *(longlong **)(lVar10 + 0x28);
        if ((int)plVar13[1] != *(int *)((longlong)plVar13 + 0x34)) {
          if (iVar7 == 0) {
            puVar16 = &DAT_1444f7a80;
            iVar8 = 0;
          }
          else {
            iVar8 = iVar7 + -1;
          }
          iVar8 = FUN_140805110(iVar8,puVar16);
          plVar18 = plVar13 + 7;
          if ((longlong *)plVar13[8] != (longlong *)0x0) {
            plVar18 = (longlong *)plVar13[8];
          }
          iVar8 = *(int *)((longlong)plVar18 +
                          ((longlong)(int)plVar13[9] - 1U & (longlong)iVar8) * 4);
          if (iVar8 != -1) {
            lVar10 = *plVar13;
            do {
              lVar19 = (longlong)iVar8;
              iVar9 = *(int *)(lVar10 + 8 + lVar19 * 0x28);
              if (iVar9 == iVar7) {
                if (1 < iVar9) {
                  iVar9 = func_0x000141c73aa0(*(undefined8 *)(lVar10 + lVar19 * 0x28),puStack_168);
                  bVar20 = iVar9 == 0;
                  goto LAB_141a7ab32;
                }
LAB_141a7acc1:
                if (((iVar8 != -1) && (lVar10 = *plVar13 + lVar19 * 0x28, lVar10 != 0)) &&
                   ((plVar13 = (longlong *)(lVar10 + 0x10), plVar13 != (longlong *)0x0 &&
                    (*plVar13 != 0)))) {
                  bVar20 = true;
                  goto LAB_141a7ab4c;
                }
                break;
              }
              bVar20 = iVar7 + iVar9 == 1;
LAB_141a7ab32:
              if (bVar20) goto LAB_141a7acc1;
              lVar10 = *plVar13;
              iVar8 = *(int *)(lVar10 + 0x20 + lVar19 * 0x28);
            } while (iVar8 != -1);
          }
        }
        bVar20 = false;
LAB_141a7ab4c:
        if (puStack_168 != (undefined *)0x0) {
          FUN_141ca4720(puStack_168);
        }
        if (bVar20) {
          *(undefined1 *)((longlong)param_1 + 0x401d1) = 1;
          plStack_140 = &lStack_178;
          lStack_178 = 0;
          uStack_170 = 0;
          FUN_140813ba0(&lStack_178,0x11);
          iVar7 = (int)uStack_170 + 0x11;
          uStack_170 = CONCAT44(uStack_170._4_4_,iVar7);
          if (uStack_170._4_4_ < iVar7) {
            FUN_1408136b0(&lStack_178);
          }
          FUN_141c6cfd0(lStack_178,&UNK_144bed5e8,0x22);
          FUN_141a5c230(auStack_100,&lStack_178);
          uVar11 = FUN_141cc0d30(auStack_100);
          uVar11 = FUN_140805450(&plStack_140,uVar11);
          FUN_141a6f0c0(param_1,2,uVar11,plStack_140);
          if (plStack_f8 != (longlong *)0x0) {
            LOCK();
            plVar13 = plStack_f8 + 1;
            lVar10 = *plVar13;
            *(int *)plVar13 = (int)*plVar13 + -1;
            UNLOCK();
            if ((int)lVar10 == 1) {
              (**(code **)*plStack_f8)(plStack_f8);
              LOCK();
              piVar1 = (int *)((longlong)plStack_f8 + 0xc);
              iVar7 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar7 == 1) {
                (**(code **)(*plStack_f8 + 8))(plStack_f8,1);
              }
            }
          }
        }
        puStack_168 = (undefined *)0x0;
        uStack_160 = 0;
        FUN_140813ba0(&puStack_168,0xf);
        iVar7 = (int)uStack_160 + 0xf;
        uStack_160 = CONCAT44(uStack_160._4_4_,iVar7);
        if (uStack_160._4_4_ < iVar7) {
          FUN_1408136b0(&puStack_168);
          iVar7 = (int)uStack_160;
        }
        puVar16 = puStack_168;
        uStack_188 = 0x3f;
        FUN_1408b88b0(puStack_168,0xf,&UNK_144b81bc8);
        plVar13 = *(longlong **)(lStack_158 + 0x28);
        if ((int)plVar13[1] != *(int *)((longlong)plVar13 + 0x34)) {
          if (iVar7 == 0) {
            iVar8 = 0;
            puVar16 = &DAT_1444f7a80;
          }
          else {
            iVar8 = iVar7 + -1;
          }
          iVar8 = FUN_140805110(iVar8,puVar16);
          plVar18 = plVar13 + 7;
          if ((longlong *)plVar13[8] != (longlong *)0x0) {
            plVar18 = (longlong *)plVar13[8];
          }
          iVar8 = *(int *)((longlong)plVar18 +
                          ((longlong)(int)plVar13[9] - 1U & (longlong)iVar8) * 4);
          if (iVar8 != -1) {
            lVar10 = *plVar13;
            do {
              lVar19 = (longlong)iVar8;
              iVar9 = *(int *)(lVar10 + 8 + lVar19 * 0x28);
              if (iVar9 == iVar7) {
                if (1 < iVar9) {
                  iVar9 = func_0x000141c73aa0(*(undefined8 *)(lVar10 + lVar19 * 0x28),puStack_168);
                  bVar20 = iVar9 == 0;
                  goto LAB_141a7ad72;
                }
LAB_141a7af4b:
                if (((iVar8 != -1) && (lVar10 = *plVar13 + lVar19 * 0x28, lVar10 != 0)) &&
                   ((plVar13 = (longlong *)(lVar10 + 0x10), plVar13 != (longlong *)0x0 &&
                    (*plVar13 != 0)))) {
                  bVar20 = true;
                  goto LAB_141a7ad8c;
                }
                break;
              }
              bVar20 = iVar7 + iVar9 == 1;
LAB_141a7ad72:
              if (bVar20) goto LAB_141a7af4b;
              lVar10 = *plVar13;
              iVar8 = *(int *)(lVar10 + 0x20 + lVar19 * 0x28);
            } while (iVar8 != -1);
          }
        }
        bVar20 = false;
LAB_141a7ad8c:
        if (puStack_168 != (undefined *)0x0) {
          FUN_141ca4720(puStack_168);
        }
        if (bVar20) {
          puStack_130 = (undefined *)0x0;
          uStack_128 = (longlong *)0x0;
          FUN_140813ba0(&puStack_130,0x11);
          iVar7 = (int)uStack_128 + 0x11;
          uStack_128 = (longlong *)CONCAT44(uStack_128._4_4_,iVar7);
          if (uStack_128._4_4_ < iVar7) {
            FUN_1408136b0(&puStack_130);
          }
          puVar16 = puStack_130;
          uStack_188 = 0x3f;
          FUN_1408b88b0(puStack_130,0x11,&UNK_144b81198);
          lVar10 = lStack_158;
          cVar6 = FUN_14144a310(*(undefined8 *)(lStack_158 + 0x28),&puStack_130);
          if (puVar16 != (undefined *)0x0) {
            FUN_141ca4720(puVar16);
          }
          if (cVar6 != '\0') {
            uVar11 = func_0x000141536050(param_1);
            FUN_141569c60(uVar11,lVar10);
          }
          uVar11 = func_0x000141536050(param_1);
          FUN_14155fa90(uVar11,lVar10);
          puStack_120 = (undefined *)0x0;
          uStack_118 = 0;
          FUN_140813ba0(&puStack_120,0x13);
          iVar7 = (int)uStack_118 + 0x13;
          uStack_118 = CONCAT44(uStack_118._4_4_,iVar7);
          if (uStack_118._4_4_ < iVar7) {
            FUN_1408136b0(&puStack_120);
          }
          puVar16 = puStack_120;
          uStack_188 = 0x3f;
          FUN_1408b88b0(puStack_120,0x13,&UNK_144bed610);
          cVar6 = FUN_14144a310(*(undefined8 *)(lVar10 + 0x28),&puStack_120);
          if (puVar16 != (undefined *)0x0) {
            FUN_141ca4720(puVar16);
          }
          if (cVar6 != '\0') {
            lStack_178 = 0;
            uStack_170 = 0;
            FUN_140813ba0(&lStack_178,0x13);
            iVar7 = (int)uStack_170 + 0x13;
            uStack_170 = CONCAT44(uStack_170._4_4_,iVar7);
            if (uStack_170._4_4_ < iVar7) {
              FUN_1408136b0(&lStack_178);
            }
            uStack_188 = 0x3f;
            FUN_1408b88b0(lStack_178,0x13,&UNK_144bed610);
            dVar4 = (double)FUN_141d9d1d0(*(undefined8 *)(lVar10 + 0x28),&lStack_178);
            _DAT_145d74ff8 = (float)dVar4;
            if (lStack_178 != 0) {
              FUN_141ca4720();
            }
          }
        }
        else {
          lVar10 = lStack_158;
        }
        plStack_140 = (longlong *)0x0;
        uStack_138 = 0;
        FUN_140813ba0(&plStack_140,0xc);
        iVar7 = (int)uStack_138 + 0xc;
        uStack_138 = CONCAT44(uStack_138._4_4_,iVar7);
        if (uStack_138._4_4_ < iVar7) {
          FUN_1408136b0(&plStack_140);
        }
        plVar13 = plStack_140;
        uStack_188 = 0x3f;
        FUN_1408b88b0(plStack_140,0xc,&UNK_144bed628);
        cVar6 = FUN_14144a310(*(undefined8 *)(lVar10 + 0x28),&plStack_140);
        if (plVar13 != (longlong *)0x0) {
          FUN_141ca4720(plVar13);
        }
        if (cVar6 != '\0') {
          psStack_150 = (short *)0x0;
          uStack_148 = 0;
          FUN_140813ba0(&psStack_150,0xc);
          iVar7 = (int)uStack_148 + 0xc;
          uStack_148 = CONCAT44(uStack_148._4_4_,iVar7);
          if (uStack_148._4_4_ < iVar7) {
            FUN_1408136b0(&psStack_150);
          }
          uStack_188 = 0x3f;
          FUN_1408b88b0(psStack_150,0xc,&UNK_144bed628);
          dVar4 = (double)FUN_141d9d1d0(*(undefined8 *)(lVar10 + 0x28),&psStack_150);
          uVar11 = func_0x00014153d070(param_1);
          lVar10 = func_0x000140b1c200(uVar11);
          *(char *)(lVar10 + 0x16d) = (char)(int)dVar4;
          if (psStack_150 != (short *)0x0) {
            FUN_141ca4720();
          }
          lVar10 = FUN_1419f9b10(param_1);
          if (lVar10 != 0) {
            FUN_1419e9110(lVar10);
          }
        }
      }
      else {
        plVar13 = (longlong *)&DAT_1444f7a80;
        if (iStack_108 != 0) {
          plVar13 = plStack_110;
        }
        iVar7 = FUN_141c73af0(plVar13,&UNK_144bed638);
        if (iVar7 == 0) {
          plVar13 = (longlong *)FUN_141a0b300(param_1);
          (**(code **)(*plVar13 + 0x298))(plVar13,param_2);
        }
        else {
          if (iStack_108 != 0) {
            plVar18 = plStack_110;
          }
          iVar7 = FUN_141c73af0(plVar18,&UNK_144bed650);
          if (iVar7 == 0) {
            lVar10 = func_0x00014153d070(param_1);
            *(undefined1 *)(lVar10 + 0x235) = 1;
            uVar11 = func_0x00014153d070(param_1);
            FUN_1415275d0(uVar11);
            uVar11 = func_0x0001414ddc50(param_1);
            FUN_1414f9910(uVar11);
          }
        }
      }
    }
    goto LAB_141a7b13c;
  }
  *(undefined1 *)(param_1 + 0x803a) = 0;
  if ((char)param_1[0x803b] == '\x01') {
    lVar10 = FUN_141a0b300(param_1);
    if (lVar10 != 0) {
      uVar11 = 0xe;
      goto LAB_141a7a06b;
    }
  }
  else if ((char)param_1[0x803b] == '\x02') {
    lVar10 = FUN_141a0b300(param_1);
    if (lVar10 != 0) {
      uVar11 = 0x48;
LAB_141a7a06b:
      lStack_178 = 0;
      uStack_170 = 0;
      FUN_141a3db10(lVar10,uVar11,&lStack_178);
    }
  }
  else {
    lVar10 = FUN_141a0b300(param_1);
    if (lVar10 != 0) {
      uVar11 = 0x66;
      goto LAB_141a7a06b;
    }
  }
  FUN_141a6e6e0(param_1[6],param_2);
  uVar11 = FUN_1414e0350(param_1);
  FUN_141500c30(uVar11,0);
  FUN_140be68a0(param_1 + 0x802d,0);
LAB_141a7b13c:
  if (plStack_110 != (longlong *)0x0) {
    FUN_141ca4720();
  }
  FUN_1443f1b00(uStack_48 ^ (ulonglong)auStack_1a8);
  return;
}


