import { CommonModule } from '@angular/common';
import { Component, OnInit, OnDestroy, ChangeDetectorRef, Inject } from '@angular/core';
import { BannerEntry } from '../../../model/sweep_data/bannerEntry';
import { StatusService } from '../../../services/status.service';
import { Subscription } from 'rxjs';

@Component({
  selector: 'app-banner-display',
  imports: [CommonModule],
  standalone: true,
  templateUrl: './banner-display.component.html',
  styleUrl: './banner-display.component.scss',
})
export class BannerDisplayComponent implements OnInit, OnDestroy {
  statusMsgs: BannerEntry[] = [];
  private _sub?: Subscription;

  constructor(
    @Inject(StatusService) private statusService: StatusService,
    private cdr: ChangeDetectorRef
  ) {}

  ngOnInit(): void {
    this._sub = this.statusService.status$.subscribe((entries) => {
      this.statusMsgs = entries ?? [];
      this.cdr.detectChanges(); // Trigger change detection
    });
  }

  ngOnDestroy(): void {
    this._sub?.unsubscribe();
  }
}
