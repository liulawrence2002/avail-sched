package com.goblinscheduler.model;

import jakarta.persistence.*;
import java.time.*;

@Entity
@Table(name = "events")
public class Event {

    @Id
    @GeneratedValue(strategy = GenerationType.IDENTITY)
    private Long id;

    @Column(name = "public_id", nullable = false, unique = true)
    private String publicId;

    @Column(name = "host_token", nullable = false, unique = true)
    private String hostToken;

    @Column(nullable = false)
    private String title;

    private String description;

    @Column(nullable = false)
    private String timezone;

    @Column(name = "slot_minutes", nullable = false)
    private int slotMinutes;

    @Column(name = "duration_minutes", nullable = false)
    private int durationMinutes;

    @Column(name = "start_date", nullable = false)
    private LocalDate startDate;

    @Column(name = "end_date", nullable = false)
    private LocalDate endDate;

    @Column(name = "daily_start_time", nullable = false)
    private LocalTime dailyStartTime;

    @Column(name = "daily_end_time", nullable = false)
    private LocalTime dailyEndTime;

    private String location;

    @Column(name = "meeting_url")
    private String meetingUrl;

    @Column(name = "results_visibility", nullable = false)
    private String resultsVisibility;

    @Column(name = "view_count", nullable = false)
    private int viewCount;

    @Column(name = "respondent_count", nullable = false)
    private int respondentCount;

    @Column(name = "final_slot_start")
    private Instant finalSlotStart;

    @Column(name = "finalized_at")
    private Instant finalizedAt;

    @Column(name = "created_at", nullable = false)
    private Instant createdAt;

    @Column(name = "deleted_at")
    private Instant deletedAt;

    private Instant deadline;

    @Column(name = "auto_finalize", nullable = false)
    private boolean autoFinalize;

    @Column(name = "reminder_sent_at")
    private Instant reminderSentAt;

    @Column(name = "agent_enabled", nullable = false)
    private boolean agentEnabled;

    @Column(name = "series_id")
    private String seriesId;

    @Column(name = "series_index")
    private Integer seriesIndex;

    @Column(name = "user_id")
    private Long userId;

    public Event() {}

    public Long getId() { return id; }
    public void setId(Long id) { this.id = id; }

    public String getPublicId() { return publicId; }
    public void setPublicId(String publicId) { this.publicId = publicId; }

    public String getHostToken() { return hostToken; }
    public void setHostToken(String hostToken) { this.hostToken = hostToken; }

    public String getTitle() { return title; }
    public void setTitle(String title) { this.title = title; }

    public String getDescription() { return description; }
    public void setDescription(String description) { this.description = description; }

    public String getTimezone() { return timezone; }
    public void setTimezone(String timezone) { this.timezone = timezone; }

    public int getSlotMinutes() { return slotMinutes; }
    public void setSlotMinutes(int slotMinutes) { this.slotMinutes = slotMinutes; }

    public int getDurationMinutes() { return durationMinutes; }
    public void setDurationMinutes(int durationMinutes) { this.durationMinutes = durationMinutes; }

    public LocalDate getStartDate() { return startDate; }
    public void setStartDate(LocalDate startDate) { this.startDate = startDate; }

    public LocalDate getEndDate() { return endDate; }
    public void setEndDate(LocalDate endDate) { this.endDate = endDate; }

    public LocalTime getDailyStartTime() { return dailyStartTime; }
    public void setDailyStartTime(LocalTime dailyStartTime) { this.dailyStartTime = dailyStartTime; }

    public LocalTime getDailyEndTime() { return dailyEndTime; }
    public void setDailyEndTime(LocalTime dailyEndTime) { this.dailyEndTime = dailyEndTime; }

    public String getLocation() { return location; }
    public void setLocation(String location) { this.location = location; }

    public String getMeetingUrl() { return meetingUrl; }
    public void setMeetingUrl(String meetingUrl) { this.meetingUrl = meetingUrl; }

    public String getResultsVisibility() { return resultsVisibility; }
    public void setResultsVisibility(String resultsVisibility) { this.resultsVisibility = resultsVisibility; }

    public int getViewCount() { return viewCount; }
    public void setViewCount(int viewCount) { this.viewCount = viewCount; }

    public int getRespondentCount() { return respondentCount; }
    public void setRespondentCount(int respondentCount) { this.respondentCount = respondentCount; }

    public Instant getFinalSlotStart() { return finalSlotStart; }
    public void setFinalSlotStart(Instant finalSlotStart) { this.finalSlotStart = finalSlotStart; }

    public Instant getFinalizedAt() { return finalizedAt; }
    public void setFinalizedAt(Instant finalizedAt) { this.finalizedAt = finalizedAt; }

    public Instant getCreatedAt() { return createdAt; }
    public void setCreatedAt(Instant createdAt) { this.createdAt = createdAt; }

    public Instant getDeletedAt() { return deletedAt; }
    public void setDeletedAt(Instant deletedAt) { this.deletedAt = deletedAt; }

    public boolean isFinalized() {
        return finalSlotStart != null;
    }

    public boolean isDeleted() {
        return deletedAt != null;
    }

    public Instant getDeadline() { return deadline; }
    public void setDeadline(Instant deadline) { this.deadline = deadline; }

    public boolean isAutoFinalize() { return autoFinalize; }
    public void setAutoFinalize(boolean autoFinalize) { this.autoFinalize = autoFinalize; }

    public Instant getReminderSentAt() { return reminderSentAt; }
    public void setReminderSentAt(Instant reminderSentAt) { this.reminderSentAt = reminderSentAt; }

    public boolean isAgentEnabled() { return agentEnabled; }
    public void setAgentEnabled(boolean agentEnabled) { this.agentEnabled = agentEnabled; }

    public String getSeriesId() { return seriesId; }
    public void setSeriesId(String seriesId) { this.seriesId = seriesId; }

    public Integer getSeriesIndex() { return seriesIndex; }
    public void setSeriesIndex(Integer seriesIndex) { this.seriesIndex = seriesIndex; }

    public Long getUserId() { return userId; }
    public void setUserId(Long userId) { this.userId = userId; }
}
