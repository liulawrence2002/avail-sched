package com.goblinscheduler.repository;

import com.goblinscheduler.model.Event;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Modifying;
import org.springframework.data.jpa.repository.Query;
import org.springframework.data.repository.query.Param;
import org.springframework.stereotype.Repository;

import java.time.Instant;
import java.util.List;
import java.util.Optional;

@Repository
public interface EventJpaRepository extends JpaRepository<Event, Long> {

    Optional<Event> findByPublicIdAndDeletedAtIsNull(String publicId);

    Optional<Event> findByHostTokenAndDeletedAtIsNull(String hostToken);

    List<Event> findByHostTokenInAndDeletedAtIsNullOrderByCreatedAtDesc(List<String> hostTokens);

    @Modifying
    @Query("UPDATE Event e SET e.viewCount = e.viewCount + 1 WHERE e.publicId = :publicId")
    int incrementViewCount(@Param("publicId") String publicId);

    @Modifying
    @Query("UPDATE Event e SET e.respondentCount = e.respondentCount + 1 WHERE e.id = :eventId")
    int incrementRespondentCount(@Param("eventId") Long eventId);

    @Modifying
    @Query("UPDATE Event e SET e.finalSlotStart = :slotStart, e.finalizedAt = :finalizedAt WHERE e.id = :eventId")
    int finalizeEvent(@Param("eventId") Long eventId, @Param("slotStart") Instant slotStart, @Param("finalizedAt") Instant finalizedAt);

    @Modifying
    @Query("UPDATE Event e SET e.deletedAt = :now WHERE e.id = :eventId AND e.deletedAt IS NULL")
    int softDelete(@Param("eventId") Long eventId, @Param("now") Instant now);

    @Modifying
    @Query("DELETE FROM Event e WHERE e.deletedAt IS NOT NULL AND e.deletedAt < :cutoff")
    int hardDeleteExpired(@Param("cutoff") Instant cutoff);

    @Modifying
    @Query("UPDATE Event e SET e.deletedAt = :now WHERE e.createdAt < :cutoff AND e.respondentCount = 0 AND e.deletedAt IS NULL AND e.finalizedAt IS NULL")
    int archiveStale(@Param("cutoff") Instant cutoff, @Param("now") Instant now);

    @Query("SELECT e FROM Event e WHERE e.deadline IS NOT NULL AND e.deadline <= :deadlineLimit AND e.deadline > :now AND e.finalizedAt IS NULL AND e.deletedAt IS NULL AND (e.reminderSentAt IS NULL OR e.reminderSentAt < e.deadline - 12 * 60 * 60)")
    List<Event> findEventsWithUpcomingDeadlines(@Param("deadlineLimit") Instant deadlineLimit, @Param("now") Instant now);

    @Query("SELECT e FROM Event e WHERE e.deadline IS NOT NULL AND e.deadline <= :now AND e.finalizedAt IS NULL AND e.deletedAt IS NULL AND e.autoFinalize = TRUE AND e.respondentCount > 0")
    List<Event> findEventsPastDeadline(@Param("now") Instant now);

    @Modifying
    @Query("UPDATE Event e SET e.reminderSentAt = :now WHERE e.id = :eventId")
    int markReminderSent(@Param("eventId") Long eventId, @Param("now") Instant now);

    @Query("SELECT e FROM Event e WHERE e.agentEnabled = TRUE AND e.finalizedAt IS NULL AND e.deletedAt IS NULL")
    List<Event> findAgentEnabledEvents();

    @Modifying
    @Query("UPDATE Event e SET e.agentEnabled = :enabled WHERE e.id = :eventId")
    int updateAgentEnabled(@Param("eventId") Long eventId, @Param("enabled") boolean enabled);

    List<Event> findByUserIdAndDeletedAtIsNullOrderByCreatedAtDesc(Long userId);
}
